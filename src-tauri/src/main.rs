#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod engine;
use engine::Server;

#[tauri::command]
async fn list_servers(subs: Vec<String>, manual: Vec<String>, game: Option<bool>) -> Vec<Server> {
    tauri::async_runtime::spawn_blocking(move || engine::list_from_subs_mode(&subs, &manual, game.unwrap_or(false)))
        .await
        .unwrap_or_default()
}

// تستِ واقعی — ناهمگام + نتیجه‌ی هر کانفیگ را همان لحظه با event می‌فرستد (تستِ زنده)
#[tauri::command]
async fn test_all(app: tauri::AppHandle, links: Vec<String>, ping_only: Option<bool>) -> Vec<(i32, i32, i32)> {
    use tauri::Emitter;
    // Reserve/reset synchronously before spawn_blocking. If the user presses
    // Stop immediately, the cancellation cannot be erased by worker startup.
    if !engine::begin_test() {
        return vec![(-2, 0, 0); links.len()];
    }
    tauri::async_runtime::spawn_blocking(move || {
        let app2 = app.clone();
        engine::test_batch(&links, ping_only.unwrap_or(false), move |i, ping, kbps| {
            let _ = app2.emit("test_result", (i, ping, kbps));
        })
    }).await.unwrap_or_default()
}

// همه‌ی کارهای شبکه‌ای ناهمگام‌اند تا رابط هرگز «Not Responding» نشود
#[tauri::command]
async fn connect(link: String, fragment: bool, bypass: Option<bool>, carrier: Option<String>, mux: Option<bool>, apps: Option<Vec<String>>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || engine::connect_via(&link, fragment, bypass.unwrap_or(false), carrier, mux.unwrap_or(false), apps.unwrap_or_default()))
        .await
        .map_err(|e| e.to_string())?
}

// کنسلِ اتصالِ در حالِ انجام (دکمه‌ی زردِ گیرکرده)
#[tauri::command]
fn cancel_connect() {
    engine::cancel_connect();
}

// Stop testing is independent from stopping the active VPN session.
#[tauri::command]
fn cancel_test() {
    engine::cancel_test();
}

#[tauri::command]
fn cancel_core_install() {
    engine::cancel_core_install();
}

// ذخیره و خواندنِ کانفیگِ رله در پوشهٔ دادهٔ اپ (تا با بستن/آپدیت پاک نشود)
#[tauri::command]
fn save_relay_settings(cfg: String) -> Result<(), String> {
    engine::save_relay_settings(&cfg)
}

#[tauri::command]
fn load_relay_settings() -> Option<String> {
    engine::load_relay_settings()
}

// رله‌ی بلک‌اوت — تونل از مسیرِ گوگل + کلادفلرِ خودِ کاربر
#[tauri::command]
async fn connect_relay(auth_key: String, script_ids: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || engine::connect_relay(&auth_key, script_ids))
        .await
        .map_err(|e| e.to_string())?
}

// حالتِ TUN/گیم — sing-box با دسترسیِ ادمین (UAC). game=true بهینه‌سازیِ تأخیر،
// boost=true گیم‌بوستِ سیستمی (کاهشِ تأخیر + نگه‌داشتنِ آپدیت‌ها + اولویتِ بازی).
#[tauri::command]
async fn connect_tun(link: String, game: bool, bypass: Option<bool>, boost: Option<bool>, game_exe: Option<String>, apps: Option<Vec<String>>, fragment: Option<bool>, mux: Option<bool>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        engine::connect_tun(&link, game, bypass.unwrap_or(false), boost.unwrap_or(true), game_exe, apps.unwrap_or_default(), fragment.unwrap_or(false), mux.unwrap_or(false))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn disconnect() {
    let _ = tauri::async_runtime::spawn_blocking(engine::disconnect).await;
}

// کدام هسته‌ها نصب نیستند (خروجیِ خالی = همه هستند)
#[tauri::command]
fn cores_status() -> Vec<String> { engine::missing_cores() }

// دانلودِ هسته‌ها داخلِ خودِ اپ (وقتی نصاب نتوانسته از GitHub بگیرد)
#[tauri::command]
async fn install_cores(app: tauri::AppHandle) -> Result<String, String> {
    use tauri::Emitter;
    engine::begin_core_install()?;
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        engine::install_cores_with_progress(|core, downloaded, total| {
            let percent = total.filter(|n| *n > 0).map(|n| (downloaded.min(n) as f64 / n as f64) * 100.0);
            let _ = app2.emit("core_install_progress", serde_json::json!({
                "core": core,
                "downloaded": downloaded,
                "total": total,
                "percent": percent,
            }));
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn is_connected() -> bool {
    engine::is_connected()
}

// failover: اگر موتور خودش سرور را عوض کرد، رابط یک‌بار به کاربر خبر دهد
#[tauri::command]
fn take_failover() -> Option<(String, i64)> {
    engine::take_failover()
}

// (Fragment, Mux) که واقعاً در اتصالِ فعلی اعمال شده‌اند
#[tauri::command]
fn opts_state() -> (bool, bool) {
    engine::opts_state()
}

// فعالیتِ اینترنت: چه سایت‌هایی از تونل باز شده‌اند (محلی و موقتی)
#[tauri::command]
async fn activity(limit: Option<usize>) -> Vec<engine::Activity> {
    let n = limit.unwrap_or(12);
    tauri::async_runtime::spawn_blocking(move || engine::activity(n)).await.unwrap_or_default()
}

// ظرفیتِ پهنای باند (Mbps) — یک دانلودِ کوتاهِ واقعی از داخلِ تونل
#[tauri::command]
async fn bandwidth_test() -> (f64, f64) {
    tauri::async_runtime::spawn_blocking(engine::bandwidth_test).await.unwrap_or((0.0, 0.0))
}

// اتصال به Cloudflare WARP (مجانی، نامحدود، بدونِ اکانت)
#[tauri::command]
async fn connect_warp(carrier: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || engine::connect_warp(carrier)).await.map_err(|e| e.to_string())?
}

// VPeeN — شبکهٔ رایگانِ VeePN (تبِ سوم؛ به‌جای Aether)
#[tauri::command]
async fn connect_vpeen(region: Option<String>, mode: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || engine::connect_vpeen(region, mode.unwrap_or_else(|| "proxy".into()))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn vpeen_locations(force: Option<bool>) -> Result<Vec<engine::vpeen::Loc>, String> {
    tauri::async_runtime::spawn_blocking(move || engine::vpeen_locations(force.unwrap_or(false))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn vpeen_ping(regions: Vec<String>) -> Vec<(String, i64)> {
    tauri::async_runtime::spawn_blocking(move || engine::vpeen_ping(regions)).await.unwrap_or_default()
}

// gool — WARP داخلِ WARP (محلِ خروجِ مجازی عوض می‌شود، از throttle رد می‌شود)
#[tauri::command]
async fn connect_gool() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(engine::connect_gool).await.map_err(|e| e.to_string())?
}

// اسکنِ endpointهای کلادفلر تا WARP روی نتِ کاربر سریع و باز باشد
#[tauri::command]
async fn warp_scan(count: Option<usize>) -> Result<String, String> {
    let n = count.unwrap_or(24);
    tauri::async_runtime::spawn_blocking(move || engine::warp_scan(n)).await.map_err(|e| e.to_string())?
}

// اپ‌های Store/UWP اجازه‌ی اتصال به پراکسیِ محلی بگیرند (یک‌بار، با ادمین)
#[tauri::command]
async fn uwp_exempt() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(engine::uwp_exempt).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn uwp_exempt_restore() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(engine::uwp_exempt_restore).await.map_err(|e| e.to_string())?
}

// پس‌دادنِ حافظه‌ی بلااستفاده به ویندوز (وقتی پنجره مخفی می‌شود)
#[tauri::command]
async fn trim_memory() {
    let _ = tauri::async_runtime::spawn_blocking(engine::trim_memory).await;
}

// اجرا هنگامِ روشن شدنِ ویندوز
#[tauri::command]
fn autostart_get() -> bool { engine::autostart_get() }

#[tauri::command]
fn autostart_set(on: bool) -> Result<(), String> { engine::autostart_set(on) }

// مقایسه‌ی مسیرِ مستقیم و تونل — برای بازی کدام بهتر است
#[tauri::command]
async fn route_advice() -> engine::RouteAdvice {
    tauri::async_runtime::spawn_blocking(engine::route_advice).await.unwrap_or_default()
}

// پینگِ زنده‌ی اتصالِ فعلی (میلی‌ثانیه، ‎-1‎ یعنی در دسترس نیست)
#[tauri::command]
async fn live_ping() -> i32 {
    tauri::async_runtime::spawn_blocking(engine::live_ping).await.unwrap_or(-1)
}

// مصرفِ داده‌ی واقعیِ اتصالِ فعلی: [بالا، پایین] به بایت
#[tauri::command]
async fn usage() -> (u64, u64) {
    tauri::async_runtime::spawn_blocking(engine::usage).await.unwrap_or((0, 0))
}

#[tauri::command]
fn get_log() -> Vec<String> {
    engine::get_log()
}

// حریم خصوصی: لاگ و فایل‌های موقت پاک شوند؛ rollback ضروریِ سیستم نگه داشته شود
#[tauri::command]
fn wipe_privacy() -> (u32, u64) {
    engine::wipe_privacy_data()
}

#[tauri::command]
async fn repair_network(deep: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || engine::repair_network(deep))
        .await.map_err(|e| e.to_string())?
}

// ── آپدیتِ خودکار ──
#[tauri::command]
async fn check_update() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(engine::check_update)
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn update_notes() -> String {
    tauri::async_runtime::spawn_blocking(engine::update_notes)
        .await.unwrap_or_default()
}

// دانلود installer جدید و اجرا (اپ با taskkill بسته می‌شود — نصاب خودش ادامه می‌دهد)
#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    let app2 = app.clone();
    let path = tauri::async_runtime::spawn_blocking(move || engine::download_update(&app2))
        .await
        .unwrap_or_else(|_| Err("دانلود شکست خورد".into()))?;
    // نمایشِ انیمیشنِ نصب قبل از بسته‌شدن
    let _ = app.emit("update_progress", serde_json::json!({
        "stage": "install", "percent": 100.0
    }));
    engine::log("نصبِ نسخهٔ جدید شروع شد…");
    // نصاب NSIS currentUser خودش اپ را می‌بندد و پس از آپدیت اجرا می‌کند
    // قبل از خروج پراکسیِ سیستم را برگردان و هسته را ببند؛ وگرنه بعد از آپدیت
    // ویندوز روی پورتِ مرده گیر می‌کند و اینترنت قطع می‌ماند.
    // نصبِ بی‌صدا (/S) تا کاربر کاری نکند؛ سپس یک watcher (PowerShell) منتظرِ
    // پایانِ نصب می‌ماند و app را دوباره اجرا می‌کند (نصاب خودِ shabgard.exe را
    // در حینِ نصب می‌کشد، پس relaunch باید بعد از خروجِ نصاب انجام شود).
    // ابتدا ۲.۵ ثانیه صبر می‌کنیم تا UIِ نصب دیده شود (sleep در threadِ جدا
    // است تا UI پاسخگو بماند).
    tauri::async_runtime::spawn_blocking(|| {
        std::thread::sleep(std::time::Duration::from_millis(2500));
    }).await.ok();
    engine::disconnect();
    // installer با پرچم /S و پنجرهٔ مخفی
    let mut cmd = std::process::Command::new(&path);
    cmd.arg("/S");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    let installer_pid = child.id();
    let exe_path = std::env::current_exe().unwrap_or_default();
    let watcher = format!(
        "try {{ Wait-Process -Id {pid} -ErrorAction Stop }} catch {{}}; Start-Sleep -Seconds 2; Start-Process -FilePath '{exe}'",
        pid = installer_pid,
        exe = exe_path.display().to_string().replace('\'', "''")
    );
    let mut wcmd = std::process::Command::new(engine::system_powershell_path());
    wcmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &watcher]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        wcmd.creation_flags(CREATE_NO_WINDOW);
    }
    let _ = wcmd.spawn();
    // نصاب خودش app را می‌کشد؛ اما برای اطمینان exit می‌کنیم
    std::process::exit(0);
}

#[tauri::command]
async fn exit_info() -> engine::NetInfo {
    tauri::async_runtime::spawn_blocking(engine::exit_info)
        .await
        .unwrap_or(engine::NetInfo { isp: String::new(), ip: String::new(), cc: String::new(), country: String::new() })
}

// تحلیلِ کاملِ نت: چطور فیلتر شده و چه نوع کانفیگی رویش بهتر کار می‌کند
#[tauri::command]
async fn analyze_net() -> engine::NetProbe {
    tauri::async_runtime::spawn_blocking(engine::analyze_net)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn detect_net() -> engine::NetInfo {
    tauri::async_runtime::spawn_blocking(engine::detect_net)
        .await
        .unwrap_or(engine::NetInfo { isp: "نامشخص".into(), ip: String::new(), cc: String::new(), country: String::new() })
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(hwnd: *mut core::ffi::c_void, op: *const u16, file: *const u16,
                     params: *const u16, dir: *const u16, show: i32) -> isize;
}

// ── کنترلِ برنامه‌ها: فهرستِ کاملِ exeهای سیستم ───────────────────────────────
// نسخهٔ قبلی فقط پنجره‌های باز (EnumWindows) را می‌خواند؛ نتیجه این بود که هیچ
// برنامهٔ نصب‌شده‌ای در فهرست نبود (سرویس‌ها، برنامه‌های تری‌دار و بازی‌ها هم
// بیرون می‌ماندند). حالا سه منبع با هم ادغام می‌شوند:
//   ۱) رجیستریِ «Programs and Features» → نامِ نمایشی + exe (DisplayIcon/InstallLocation)
//   ۲) همهٔ پروسه‌های در حالِ اجرا (Toolhelp32 — نه فقط پنجره‌دار)
//   ۳) پیمایشِ پوشه‌های نصب برای exeهایی که در رجیستری نیستند (بازی‌ها، ابزارها)
#[derive(serde::Serialize, Clone)]
pub struct InstalledApp {
    pub name: String,
    pub exe: String,     // chrome.exe (کوچک)
    pub path: String,    // مسیرِ اصلی (حافظه‌دار)
    pub running: bool,
    pub store: bool,     // UWP/Store
    pub source: String,  // installed | running | disk
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(root: usize, sub: *const u16, opts: u32, sam: u32, out: *mut usize) -> i32;
    fn RegEnumKeyExW(h: usize, idx: u32, name: *mut u16, name_len: *mut u32, res: *mut u32,
                     class: *mut u16, class_len: *mut u32, ft: *mut u64) -> i32;
    fn RegQueryValueExW(h: usize, name: *const u16, res: *mut u32, ty: *mut u32,
                        data: *mut u8, len: *mut u32) -> i32;
    fn RegCloseKey(h: usize) -> i32;
}

const HKLM: usize = 0x8000_0002;
const HKCU: usize = 0x8000_0001;
const KEY_READ: u32 = 0x0002_0019;
const WOW64_64: u32 = 0x0100;
const WOW64_32: u32 = 0x0200;
const UNINSTALL: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall";

unsafe fn reg_open(root: usize, path: &str, extra: u32) -> Option<usize> {
    let mut h: usize = 0;
    let p = wide(path);
    (RegOpenKeyExW(root, p.as_ptr(), 0, KEY_READ | extra, &mut h) == 0 && h != 0).then_some(h)
}

unsafe fn reg_string(h: usize, name: &str) -> Option<String> {
    let n = wide(name);
    let (mut ty, mut len) = (0u32, 0u32);
    // فقط اندازه را می‌پرسیم: مقدارِ موجود ERROR_MORE_DATA (۲۳۴) برمی‌گرداند و این طبیعی است.
    let _ = RegQueryValueExW(h, n.as_ptr(), std::ptr::null_mut(), &mut ty, std::ptr::null_mut(), &mut len);
    if len == 0 || len > 32_768 { return None; }
    let mut buf = vec![0u8; len as usize + 2];
    if RegQueryValueExW(h, n.as_ptr(), std::ptr::null_mut(), &mut ty, buf.as_mut_ptr(), &mut len) != 0 { return None; }
    buf.truncate(len as usize);
    if ty != 1 && ty != 2 { return None; }   // فقط REG_SZ / REG_EXPAND_SZ
    let mut u: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    while u.last() == Some(&0) { u.pop(); }
    let s = String::from_utf16_lossy(&u).trim().to_string();
    (!s.is_empty()).then_some(s)
}

// exe را از DisplayIcon بیرون می‌کشد: "C:\App\app.exe,0" یا "\"C:\App\App.exe\""
fn icon_exe(icon: &str) -> Option<String> {
    let mut s = icon.trim();
    if let Some(rest) = s.strip_prefix('"') {
        let end = rest.find('"').unwrap_or(rest.len());
        s = &rest[..end];
    } else if let Some((head, _)) = s.split_once(',') {
        s = head;
    }
    let s = s.trim();
    (s.to_lowercase().ends_with(".exe") && std::path::Path::new(s).exists()).then(|| s.to_string())
}

// InstallLocation داده شده → تنها exeِ معنادارِ آن پوشه
fn pick_exe_in(dir: &str) -> Option<String> {
    let rd = std::fs::read_dir(dir.trim()).ok()?;
    let mut found: Vec<String> = vec![];
    for e in rd.flatten().take(400) {
        let n = e.file_name().to_string_lossy().to_lowercase();
        if n.ends_with(".exe") && !is_noise_exe(&n) {
            found.push(e.path().to_string_lossy().to_string());
        }
    }
    (found.len() == 1).then(|| found.remove(0))
}

// نصاب/آپدیتر/کرش‌هندلر/آنتی‌چیت‌های بی‌ربط را از فهرست بیرون می‌گذارد
fn is_noise_exe(n: &str) -> bool {
    const BAD: [&str; 21] = ["unins", "uninstall", "setup", "install", "update", "crash",
        "helper", "report", "vcredist", "vc_redist", "dxsetup", "oalinst", "elevat", "maint",
        "repair", "register", "diagnos", "notif", "7za", "aria2", "shabgard"];
    BAD.iter().any(|b| n.contains(b))
}

fn pretty_name(exe: &str) -> String {
    let low = exe.to_lowercase();
    let stem = low.trim_end_matches(".exe");
    let s: String = stem.chars().map(|c| if c == '-' || c == '_' { ' ' } else { c }).collect();
    let mut ch = s.chars();
    match ch.next() {
        Some(c) => c.to_uppercase().to_string() + ch.as_str(),
        None => exe.to_string(),
    }
}

fn walk_exes(dir: &std::path::Path, depth: u32, out: &mut Vec<String>) {
    if depth == 0 || out.len() >= 3000 { return; }
    let Ok(rd) = std::fs::read_dir(dir) else { return; };
    for e in rd.flatten() {
        if out.len() >= 3000 { return; }
        let p = e.path();
        let Ok(ft) = e.file_type() else { continue; };
        if ft.is_dir() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if n.starts_with('$') || matches!(n.as_str(),
                "installer" | "winsxs" | "windowsapps" | "temp" | "cache" | "common files"
                | "windows defender" | "updates") { continue; }
            walk_exes(&p, depth - 1, out);
        } else if ft.is_file() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if n.ends_with(".exe") && !is_noise_exe(&n) {
                out.push(p.to_string_lossy().to_string());
            }
        }
    }
}

#[repr(C)]
struct ProcEntryW {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut core::ffi::c_void;
    fn Process32FirstW(s: *mut core::ffi::c_void, e: *mut ProcEntryW) -> i32;
    fn Process32NextW(s: *mut core::ffi::c_void, e: *mut ProcEntryW) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut core::ffi::c_void;
    fn CloseHandle(h: *mut core::ffi::c_void) -> i32;
    fn QueryFullProcessImageNameW(h: *mut core::ffi::c_void, flags: u32,
                                  buf: *mut u16, size: *mut u32) -> i32;
}

// مسیرِ کاملِ همهٔ پروسه‌های در حالِ اجرا (پروسه‌هایی که دسترسی نداریم رد می‌شوند)
fn running_paths() -> Vec<String> {
    let mut out: Vec<String> = vec![];
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x2, 0);
        if snap.is_null() || snap as isize == -1 { return out; }
        let mut e: ProcEntryW = std::mem::zeroed();
        e.dw_size = std::mem::size_of::<ProcEntryW>() as u32;
        let mut ok = Process32FirstW(snap, &mut e);
        while ok != 0 {
            if e.th32_process_id != 0 {
                let h = OpenProcess(0x1000, 0, e.th32_process_id);   // QUERY_LIMITED_INFORMATION
                if !h.is_null() {
                    let mut buf = [0u16; 1024];
                    let mut sz = 1024u32;
                    if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut sz) != 0 && sz > 0 {
                        out.push(String::from_utf16_lossy(&buf[..sz as usize]));
                    }
                    CloseHandle(h);
                }
            }
            ok = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
    }
    out
}

fn scan_installed_apps() -> Vec<InstalledApp> {
    use std::collections::HashMap;
    let mut map: HashMap<String, InstalledApp> = HashMap::new();

    // ۱) پوشه‌های نصب
    let mut paths: Vec<String> = vec![];
    for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
        if let Ok(d) = std::env::var(var) { walk_exes(std::path::Path::new(&d), 4, &mut paths); }
    }
    if let Ok(la) = std::env::var("LOCALAPPDATA") {
        walk_exes(&std::path::Path::new(&la).join("Programs"), 4, &mut paths);
    }
    for full in paths {
        let key = full.to_lowercase();
        let exe = full.rsplit('\\').next().unwrap_or("").to_string();
        if exe.is_empty() { continue; }
        map.entry(key).or_insert_with(|| InstalledApp {
            name: pretty_name(&exe), exe, path: full, running: false,
            store: false, source: "disk".into(),
        });
    }

    // ۲) رجیستری — نامِ نمایشی و exeِ واقعیِ برنامه‌های نصب‌شده
    unsafe {
        for (root, extra) in [(HKLM, WOW64_64), (HKLM, WOW64_32), (HKCU, 0u32)] {
            let Some(root_key) = reg_open(root, UNINSTALL, extra) else { continue };
            let mut idx = 0u32;
            loop {
                let mut nb = [0u16; 255];
                let mut nl = nb.len() as u32;
                if RegEnumKeyExW(root_key, idx, nb.as_mut_ptr(), &mut nl, std::ptr::null_mut(),
                                 std::ptr::null_mut(), std::ptr::null_mut(),
                                 std::ptr::null_mut()) != 0 { break; }
                idx += 1;
                let sub = String::from_utf16_lossy(&nb[..nl as usize]);
                let Some(ch) = reg_open(root, &format!("{UNINSTALL}\\{sub}"), extra) else { continue };
                let name = reg_string(ch, "DisplayName");
                // SystemComponent = 1 → جزءِ ویندوز است، نشان نده
                let mut sys = [0u8; 4];
                let mut l = 4u32;
                let nm = wide("SystemComponent");
                let is_sys = RegQueryValueExW(ch, nm.as_ptr(), std::ptr::null_mut(),
                    std::ptr::null_mut(), sys.as_mut_ptr(), &mut l) == 0 && sys[0] != 0;
                let icon = reg_string(ch, "DisplayIcon");
                let loc = reg_string(ch, "InstallLocation");
                RegCloseKey(ch);
                if is_sys { continue; }
                let Some(name) = name else { continue };
                let path = icon.as_deref().and_then(icon_exe)
                    .or_else(|| loc.as_deref().and_then(pick_exe_in));
                let Some(path) = path else { continue };
                let key = path.to_lowercase();
                let exe = path.rsplit('\\').next().unwrap_or("").to_string();
                let store = key.contains("\\windowsapps\\");
                let entry = map.entry(key).or_insert_with(|| InstalledApp {
                    name: name.clone(), exe, path: path.clone(), running: false,
                    store, source: "installed".into(),
                });
                entry.name = name;          // نامِ رجیستری بر نامِ فایل اولویت دارد
                entry.source = "installed".into();
                entry.store = store;
            }
            RegCloseKey(root_key);
        }
    }

    // ۳) در حالِ اجرا (شاملِ چیزهایی که در دو مرحلهٔ بالا نیستند)
    for full in running_paths() {
        let key = full.to_lowercase();
        // سرویس/هلپرهای خودِ ویندوز و خودمان را نشان نده
        if key.contains("\\windows\\system32\\") || key.contains("\\windows\\systemapps\\")
            || key.contains("\\windows defender\\") || key.contains("\\shabgard.exe") { continue; }
        let exe = full.rsplit('\\').next().unwrap_or("").to_string();
        if exe.is_empty() || !exe.ends_with(".exe") { continue; }
        let entry = map.entry(key.clone()).or_insert_with(|| InstalledApp {
            name: pretty_name(&exe), exe, path: full.clone(), running: true,
            store: key.contains("\\windowsapps\\"), source: "running".into(),
        });
        entry.running = true;
    }

    // ترتیب: در حالِ اجرا ← نصب‌شده (نامِ واقعی) ← exeهای خامِ پوشه‌ها
    fn rank(a: &InstalledApp) -> u8 {
        if a.running { 0 } else if a.source == "installed" { 1 } else { 2 }
    }
    let mut v: Vec<InstalledApp> = map.into_values().collect();
    v.sort_by(|a, b| rank(a).cmp(&rank(b))
        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    v.truncate(1200);
    v
}

// فهرست یک‌بار خوانده و کش می‌شود؛ دکمهٔ «اسکن» با force آن را نو می‌کند.
#[tauri::command]
async fn list_apps(force: Option<bool>) -> Vec<InstalledApp> {
    static CACHE: std::sync::Mutex<Option<Vec<InstalledApp>>> = std::sync::Mutex::new(None);
    if !force.unwrap_or(false) {
        if let Ok(g) = CACHE.lock() {
            if let Some(v) = g.as_ref() { return v.clone(); }
        }
    }
    let v = tauri::async_runtime::spawn_blocking(scan_installed_apps)
        .await.unwrap_or_default();
    if let Ok(mut g) = CACHE.lock() { *g = Some(v.clone()); }
    v
}

// فقط لینکِ http(s)ی سالم را در مرورگرِ سیستم باز می‌کند (بدونِ cmd → تزریقِ دستور ممکن نیست)
#[tauri::command]
fn open_url(url: String) {
    if !(url.starts_with("https://") || url.starts_with("http://")) { return; }
    // هیچ کاراکترِ کنترلی/خطرناک/فاصله مجاز نیست
    if url.len() > 2048 || url.chars().any(|c| c.is_control() || c.is_whitespace()
        || matches!(c, '"' | '\'' | '<' | '>' | '|' | '^' | '`')) { return; }
    unsafe {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = std::ffi::OsStr::new(&url).encode_wide().chain(std::iter::once(0)).collect();
        let op: Vec<u16> = std::ffi::OsStr::new("open").encode_wide().chain(std::iter::once(0)).collect();
        ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), wide.as_ptr(),
                      std::ptr::null(), std::ptr::null(), 1);
    }
}

fn main() {
    // ── سبک‌سازیِ WebView2 (باید قبل از ساختِ پنجره ست شود) ──────────────
    // رابطِ ما ثابت و ساده است و به شتاب‌دهنده‌ی GPU نیازی ندارد؛ خاموش‌کردنش
    // مصرفِ GPU را عملاً صفر می‌کند و یکی-دو پروسه هم کمتر می‌شود.
    // محدود کردنِ رندرر و حافظه‌ی JS هم مصرفِ رم را پایین می‌آورد.
    std::env::set_var(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "--disable-gpu --disable-gpu-compositing --disable-software-rasterizer          --renderer-process-limit=1 --disable-dev-shm-usage          --disable-features=AudioServiceOutOfProcess,CalculateNativeWinOcclusion          --js-flags=--max-old-space-size=96",
    );
    // پوشهٔ هسته‌ها را زود بساز؛ فایل‌های Xray و sing-box در بستهٔ سورس
    // تعبیه نشده‌اند و پیش از اتصال از مسیر نصبِ امن دریافت می‌شوند.
    engine::ensure_cores();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_focus();
                let _ = w.unminimize();
            }
        }))
        .on_window_event(|win, event| {
            // ذخیرهٔ هندسهٔ پنجره — دفعهٔ بعد همان‌جا و هم‌اندازه بالا بیاید
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if let (Ok(x), Ok(y), Ok(w), Ok(h)) = (win.outer_position().map(|p| p.x), win.outer_position().map(|p| p.y), win.inner_size().map(|s| s.width), win.inner_size().map(|s| s.height)) {
                    let _ = std::fs::write(engine::app_data_dir().join("win_geometry.txt"), format!("{x} {y} {w} {h}"));
                }
            }
        })
        .setup(|app| {
            use tauri::Manager;
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
            // بازیابیِ هندسهٔ پنجره از اجرای قبل (اگر روی صفحه هست)
            if let Some(w) = app.get_webview_window("main") {
                if let Ok(txt) = std::fs::read_to_string(engine::app_data_dir().join("win_geometry.txt")) {
                    let nums: Vec<i32> = txt.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    if nums.len() == 4 {
                        let (x, y, wd, ht) = (nums[0], nums[1], nums[2], nums[3]);
                        // فقط اگر کاملاً داخل یک مانیتور است — وگرنه پیش‌فرض
                        // outer_position/inner_size are physical pixels; restore them in the same unit.
                        let on_screen = x > -200 && y > -200 && wd > 300 && ht > 300 && wd < 10000 && ht < 10000;
                        if on_screen {
                            let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
                            let _ = w.set_size(tauri::PhysicalSize::new(wd as u32, ht as u32));
                        }
                    }
                }
            }
            if let Ok(res) = app.path().resource_dir() {
                engine::set_bin_dir(res.join("binaries"));
            }
            // بازمانده‌های اجرای قبلی (کرش/کیل) را تمیز کن — بوستِ سیستم برگردد
            std::thread::spawn(engine::cleanup_stale);
            // لاگِ فعالیت هرگز بزرگ‌تر از ۵ مگ نشود — حتی وقتی اپ ساعت‌ها در سینی است
            engine::start_log_rotator();
            // اگر ویندوز ما را در استارتاپ اجرا کرده (--tray)، ساکت برو به سینی
            if std::env::args().any(|a| a == "--tray") {
                if let Some(w) = app.get_webview_window("main") { let _ = w.hide(); }
            }
            // ── System Tray ──
            // منوی کامل: قطع/وصلِ سریع بدون بازکردن پنجره (مثل v2rayN/Hiddify)
            let show = MenuItem::with_id(app, "show", "Show · نمایش", true, None::<&str>)?;
            let disconnect_mi = MenuItem::with_id(app, "tray_disconnect", "Disconnect · قطع", true, None::<&str>)?;
            let best = MenuItem::with_id(app, "tray_best", "Connect to best · بهترین سرور", true, None::<&str>)?;
            let warp = MenuItem::with_id(app, "tray_warp", "WARP", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit · خروج", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &disconnect_mi, &best, &warp, &quit])?;
            let _tray = TrayIconBuilder::with_id("shabgard")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Shabgard")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => { if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus(); } }
                    "quit" => { engine::disconnect(); app.exit(0); }
                    "tray_disconnect" => { engine::log("قطع از سینی"); std::thread::spawn(engine::disconnect); }
                    // وصل‌شدن به بهترین/وارپ از سینی: آخرین لینکِ موفق (یا اولین زندهٔ لیست کش) استفاده می‌شود.
                    // سنگین است → ترد جدا تا UI سینی قفل نشود؛ نتیجه در لاگ می‌آید.
                    "tray_best" => {
                        engine::log("اتصال به بهترین از سینی…");
                        std::thread::spawn(|| {
                            if let Some(link) = engine::best_cached_link() {
                                let _ = engine::connect_via(&link, false, true, None, false, vec![]);
                            } else { engine::log("سروری برای اتصال نیست — یکبار از داخل برنامه «تست همه» بزن"); }
                        });
                    }
                    "tray_warp" => {
                        engine::log("WARP از سینی…");
                        std::thread::spawn(|| { let _ = engine::connect_warp(None); });
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus(); }
                    }
                })
                .build(app)?;
            // ── وضعیت در tooltipِ سینی ──
            // آیکونِ سینی همیشه نشانِ خودِ برنامه می‌ماند (عوض‌شدنش با یک دایرهٔ رنگی
            // آیکونِ برند را از سینی حذف می‌کرد)؛ فقط متنِ tooltip وضعیت را می‌گوید.
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut last: Option<bool> = None;
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let on = engine::is_connected();
                    if last == Some(on) { continue; }
                    last = Some(on);
                    if let Some(tr) = app_handle.tray_by_id("shabgard") {
                        let _ = tr.set_tooltip(Some(if on { "Shabgard — متصل" } else { "Shabgard — قطع" }));
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|win, event| {
            // ضربدر → برو به tray (VPN وصل می‌ماند)، نه خروج
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = win.hide();
                // رفتیم تو سینی → حافظه‌ی کاری را به ویندوز پس بده
                std::thread::spawn(engine::trim_memory);
                api.prevent_close();
            }
        })
                    .invoke_handler(tauri::generate_handler![
                opts_state,
                            list_servers, cores_status, install_cores, cancel_core_install, test_all, take_failover, connect, connect_tun, save_relay_settings, load_relay_settings, connect_relay, cancel_connect, cancel_test, disconnect, is_connected, usage, activity, bandwidth_test, live_ping, connect_warp, connect_vpeen, vpeen_locations, vpeen_ping, connect_gool, warp_scan, route_advice, uwp_exempt, uwp_exempt_restore, trim_memory, autostart_get, autostart_set, open_url, get_log, wipe_privacy, repair_network, list_apps, check_update, update_notes, install_update, get_app_version, detect_net, exit_info, analyze_net
        ])
        .run(tauri::generate_context!())
        .expect("error running shabgard");
    engine::disconnect();
}
