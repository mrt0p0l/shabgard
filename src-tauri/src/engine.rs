// موتورِ شبگرد — پورتِ منطقِ پایتون به Rust: پارسِ کانفیگ، ساب، اتصالِ xray، پینگ، پراکسیِ سیستم.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Read;
use std::net::TcpStream;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

mod caps;   // حافظهٔ تواناییِ هر کانفیگ (Fragment)
pub mod vpeen;  // VPeeN — شبکهٔ رایگانِ VeePN (تبِ سوم)

const NOWIN: u32 = 0x0800_0000; // CREATE_NO_WINDOW
// ── منابعِ کانفیگ ──────────────────────────────────────────────────────────
// چند منبعِ مستقل: اگر یکی فیلتر/قطع شد، بقیه جبران می‌کنند. همه در load_servers
// «موازی» گرفته می‌شوند و ادغام (بدون تکرار) می‌شوند.
// sub.txt = همه‌ی کانفیگ‌های خودمان (چند کانفیگ per کشور) — اپ per کشور گروه می‌کند
// ⚠️ آدرسِ منبعِ اصلی به‌صورتِ base64 در آمده (نه plaintext) تا از رشته‌های باینری/
// لاگِ ISP مستقیم قابل‌خواندن نباشد — obfuscation ساده، نه رمزنگاری.
fn deobf(b64: &str) -> String { b64_str(b64) }
pub const CLOUD_SUB_B64: &str = "aHR0cHM6Ly9yYXcuZ2l0aHVidXNlcmNvbnRlbnQuY29tL21ydDBwMGwvY29uZmlnLWNsb3VkL21haW4vc3ViLnR4dA==";
pub const GAME_SUB_B64: &str = "aHR0cHM6Ly9yYXcuZ2l0aHVidXNlcmNvbnRlbnQuY29tL21ydDBwMGwvY29uZmlnLWNsb3VkL21haW4vZ2FtZS50eHQ=";
// فالبکِ تعبیه‌شده — وقتی هیچ سابی در دسترس نباشد (مثلاً روی مخابرات)،
// دست‌کم کانفیگ‌هایِ آخرینِ build موجود باشند تا «یک پینگ» هم نباشد.
const FALLBACK_SUB: &str = include_str!("fallback_sub.txt");
// منابعِ عمومی — اولویت با منابعِ «تست‌شده و کیوریت‌شده» (کیفیت بالا)، بعد تجمیع‌گرها (حجم)
const PUBLIC_SUBS: &[&str] = &[
    // ── منابعِ کیوریت‌شده (تست‌شده روی نت‌های ایران، کیفیت بالا) ──
    // CNT-Cafe — ۲۰۰ کانفیگِ تست‌شده، ۶ بار در روز refresh، کانفیگ‌های مرده حذف می‌شوند
    "https://raw.githubusercontent.com/CNT-Cafe/Public-Configs/main/%E2%9C%A7%20Public%20Configs",
    "https://cdn.jsdelivr.net/gh/CNT-Cafe/Public-Configs@main/%E2%9C%A7%20Public%20Configs",
    // bridgerzan — تست‌شده روی TCI/MCI/Rightel/Irancell، پینگ ۸۰-۴۰۰ms
    "https://raw.githubusercontent.com/bridgerzan/v2ray-config/main/configs.txt",
    "https://cdn.jsdelivr.net/gh/bridgerzan/v2ray-config@main/configs.txt",
    // MahanKenway/Freedom-V2Ray — auto-test هر ۲ ساعت، Reality/VLESS/VMess/Trojan (1714 کانفیگ)
    "https://raw.githubusercontent.com/MahanKenway/Freedom-V2Ray/main/configs/mix.txt",
    // Farid-Karimi/Config-Collector — جمع‌آوری از کانال‌های تلگرام، بروزرسانی هر ۱۲ ساعت
    "https://raw.githubusercontent.com/Farid-Karimi/Config-Collector/main/mixed_iran.txt",
    "https://raw.githubusercontent.com/Farid-Karimi/Config-Collector/main/vless_iran.txt",
    // miladtahanian/Config-Collector — جمع‌آوری از تلگرام، بروزرسانی هر ۳۰ دقیقه
    "https://raw.githubusercontent.com/miladtahanian/Config-Collector/main/mixed_iran.txt",
    // ── تجمیع‌گرها (حجمِ بالا، کیفیتِ متوسط — fallback) ──
    // barry-far — بزرگ‌ترین تجمیع‌گرِ ایرانی، هر روز آپدیت
    "https://raw.githubusercontent.com/barry-far/V2ray-Config/main/All_Configs_Sub.txt",
    "https://cdn.jsdelivr.net/gh/barry-far/V2ray-Config@main/All_Configs_Sub.txt",
    "https://fastly.jsdelivr.net/gh/barry-far/V2ray-Config@main/All_Configs_Sub.txt",
    // mahdibland Eternity — قدیمی و پایدار
    "https://raw.githubusercontent.com/mahdibland/ShadowsocksAggregator/master/Eternity.txt",
    "https://cdn.jsdelivr.net/gh/mahdibland/V2RayAggregator@master/sub/sub_merge.txt",
];

#[derive(Serialize, Deserialize, Clone)]
pub struct Server {
    pub link: String,
    pub name: String,
    #[serde(default)]
    pub cc: String,
    pub ping: Option<i32>,
    #[serde(default)]
    pub icon: String,
}

// child = xray (حالتِ پراکسی) ؛ sb = هندلِ پروسه‌ی sing-box یا رَپِرِ گیم‌بوست (حالتِ TUN/گیم، ادمین)
// stop = فایلِ پرچمِ توقف؛ در حالتِ گیم‌بوست با ساختنِ این فایل به رَپر می‌گوییم تنظیماتِ سیستم را برگرداند و ببندد
struct Eng { child: Option<Child>, exe: Option<PathBuf>, sb: Option<isize>, stop: Option<PathBuf>, connected: bool, link: Option<String>, cfg: Option<PathBuf>,     port: u16, mport: u16, gen: u64,
    // فایلِ کانفیگِ xrayِ زنجیره‌ی Fragment در حالتِ TUN (باید موقعِ قطع پاک شود)
    chain_cfg: Option<PathBuf>,
    // آیا در *همین* اتصال Fragment و Mux واقعاً اعمال شدند؟ (UI همین را نشان می‌دهد)
    frag_active: bool, mux_active: bool }

// Kill Switch: اگر xray ناخواسته بمیرد، تا وقتی «متصل» هستیم دوباره بالا می‌آورد.
// پراکسیِ سیستم روی همان پورت می‌ماند، پس در فاصله‌ی افت هم ترافیک نشت نمی‌کند (fail-closed).
fn watchdog(gen: u64) {
    let mut revives: u32 = 0;
    loop {
        // ۵ ثانیه (به‌جای ۲) — برای تشخیصِ افتادنِ تونل کافی است و بیدارباشِ
        // CPU را کم می‌کند (این نخ تا وقتی وصلی زنده است).
        std::thread::sleep(Duration::from_secs(5));

        // ── ۱) وضعیت را زیرِ قفل بخوان و فوراً رها کن.
        // ⚠️ قبلاً probe_direct/probe_proxy زیرِ همین قفل اجرا می‌شد؛ با تایم‌اوتِ
        // ۸ ثانیه‌ایِ هر URL، تا ~۱۶ ثانیه قفلِ موتور گرفته می‌شد و در آن مدت
        // «قطع/وصل/آمار» و رابط کار نمی‌کرد (گیرکردنِ اپ هنگامِ اتصال).
        let (is_tun, _port, tun_alive) = {
            let g = eng().lock().unwrap();
            if g.gen != gen || !g.connected { return; }
            let alive = match g.sb { Some(h) => handle_alive(h), None => false };
            (g.sb.is_some(), g.port, alive)
        };
        let child_dead = if is_tun { false } else {
            let mut g = eng().lock().unwrap();
            if g.gen != gen || !g.connected { return; }
            match g.child.as_mut() { Some(c) => c.try_wait().ok().flatten().is_some(), None => true }
        };

        // ── حالتِ TUN/گیم ──
        // اینجا نمی‌شود بی‌سروصدا دوباره بالا آورد (UAC لازم است)، و بدتر: وقتی sing-box
        // می‌میرد مسیرِ tun برداشته می‌شود و ترافیک مستقیم می‌رود. پس وضعیت را «قطع»
        // می‌کنیم تا رابط دروغ نگوید و کاربر بداند باید دوباره وصل شود.
        if is_tun {
            if !tun_alive {
                let stop = { let mut g = eng().lock().unwrap();
                    if g.gen != gen || !g.connected { return; }
                    let stop = g.stop.take();
                    g.sb = None; g.connected = false; g.link = None;
                    g.frag_active = false; g.mux_active = false;
                    if let Some(p) = g.cfg.take() { let _ = std::fs::remove_file(p); }
                    if let Some(mut c) = g.child.take() { let _ = c.kill(); }   // لایه‌ی Fragment هم بسته شود
                    if let Some(p) = g.chain_cfg.take() { let _ = std::fs::remove_file(p); }
                    stop };
                if let Some(flag) = stop { let _ = std::fs::write(&flag, b"stop"); } // بوست برگردد
                log("⚠️ تونلِ TUN افتاد — قطع شد (دوباره وصل شو)");
                return;
            }
            // سیستم‌تست (probe_direct) حذف شد: پروسهٔ زنده = تونلِ زنده.
            // قبلاً این probe بعد از چند دقیقه اتصال را «خراب» اعلام می‌کرد و قطع می‌شد.
            continue;
        }

        // ── سیستم‌تست (probe_proxy) حذف شد: اتصال تا وقتی هسته زنده است پابرجاست.
        // قبلاً این probe بعد از چند دقیقه اتصال را «خراب» اعلام می‌کرد و قطع می‌شد.


        if child_dead {
            // VPeeN پروسهٔ جدا ندارد (پراکسی داخلِ خودِ اپ است) — پس watchdog
            // نباید آن را «مرده» حساب کند و قطعش کند.
            let live_link = { let g = eng().lock().unwrap(); if g.gen != gen { return; } g.link.clone() };
            if live_link.as_deref() == Some("__vpeen__") { continue; }
            // Aether (WARP روی MASQUE) آرگومان‌های خودش را دارد و watchdog نمی‌تواند
            // دوباره بالا بیاورَدش — پس صادقانه قطع می‌کنیم تا رابط دروغ نگوید.
            if live_link.as_deref() == Some("__aether__") {
                let child = { let mut g = eng().lock().unwrap();
                    if g.gen != gen { return; }
                    g.connected = false; g.link = None;
                    g.child.take() };
                if let Some(mut c) = child { let _ = c.kill(); }
                unset_proxy();
                log("⚠️ اتصالِ Aether افتاد — دوباره وصل شو");
                return;
            }
            // ⚠️ سقفِ تلاش: قبلاً اگر هسته بلافاصله می‌مُرد (سرورِ مرده)، هر ۵ ثانیه
            // یک پروسهٔ تازه ساخته می‌شد و بی‌نهایت ادامه داشت (CPU/رم/دیتا).
            if revives >= 3 {
                // هستهٔ همین سرور مدام می‌مرد → به‌جای قطع، سرورِ بعدیِ کش را امتحان کن
                let cur = { let g = eng().lock().unwrap(); if g.gen != gen { return; } g.link.clone() };
                if let Some(l) = cur {
                    if failover_to_next(&l, "این سرور دیگر بالا نمی‌آید") { return; }
                }
                log("⚠️ اتصال دوباره برقرار نشد — قطع شد");
                let child = { let mut g = eng().lock().unwrap();
                    if g.gen != gen { return; }
                    g.connected = false; g.link = None;
                    let c = g.child.take();
                    if let Some(p) = g.cfg.take() { let _ = std::fs::remove_file(p); }
                    c };
                if let Some(mut c) = child { let _ = c.kill(); }
                unset_proxy();
                return;
            }
            log("اتصال افت کرد — تلاشِ خودکار برای اتصالِ مجدد…");
            let (exe, cfg) = { let g = eng().lock().unwrap();
                if g.gen != gen { return; }
                (g.exe.clone().unwrap_or_else(|| bin("xray.exe")), g.cfg.clone()) };
            if let Some(cfg) = cfg {
                let is_relay = exe.file_name().map(|n| n == "relay.exe").unwrap_or(false);
                // رله آرگومانِ متفاوتی دارد (`-c` بدونِ `run`) و باید CAِ ثابتش را ببیند
                let mut cmd = Command::new(&exe);
                if is_relay { cmd.arg("-c").arg(&cfg).env("DFT_CA_DIR", app_data_dir().join("relay-ca")); }
                else { cmd.arg("run").arg("-c").arg(&cfg); }
                match cmd
                    .env("XRAY_LOCATION_ASSET", asset_dir())
                    .creation_flags(NOWIN).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped())
                    .spawn()
                {
                    Ok(mut child) => {
                        attach_core_log(&mut child);
                        adopt(child.id());
                        revives += 1;
                        let mut g = eng().lock().unwrap();
                        if g.gen != gen {                       // وسطِ کار قطع شد
                            drop(g);
                            let mut c = child; let _ = c.kill();
                            return;
                        }
                        g.child = Some(child);
                        log(format!("دوباره متصل شد ✅ (تلاش {revives})"));
                    }
                    Err(e) => { revives += 1; log(format!("اجرای دوباره نشد: {e}")); }
                }
            }
        }
    }
}

// نسلِ اتصال — برای «کنسل»: هر بار که کاربر کنسل می‌زند این جلو می‌رود و
// اتصالِ در حالِ انجام در اولین ایستگاه خودش را می‌کُشد و برمی‌گردد.
fn connect_gen() -> &'static std::sync::atomic::AtomicU64 {
    static G: OnceLock<std::sync::atomic::AtomicU64> = OnceLock::new();
    G.get_or_init(|| std::sync::atomic::AtomicU64::new(0))
}
fn cur_gen() -> u64 { connect_gen().load(std::sync::atomic::Ordering::SeqCst) }
pub fn cancel_connect() {
    connect_gen().fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    log("کنسل شد");
}

fn eng() -> &'static Mutex<Eng> {
    static E: OnceLock<Mutex<Eng>> = OnceLock::new();
    E.get_or_init(|| Mutex::new(Eng { child: None, exe: None, sb: None, stop: None, connected: false, link: None, cfg: None, port: 0, mport: 0, gen: 0, chain_cfg: None, frag_active: false, mux_active: false }))
}

// ==========================================================================
//   Job Object — بچه‌پروسه‌ها با مرگِ اپ می‌میرند
//   در ویندوز بچه‌پروسه با بسته‌شدنِ پدر نمی‌میرد. نتیجه: اگر اپ کرش کند یا با
//   Task Manager بسته شود، xray/sing-box/relay یتیم می‌مانند، فایل‌ها قفل می‌شوند
//   (خطای «Error opening file for writing» موقعِ نصبِ نسخه‌ی جدید) و پراکسی رها
//   می‌ماند. با گذاشتنِ هر بچه در یک Job با KILL_ON_JOB_CLOSE این مشکل ریشه‌کن می‌شود.
// ==========================================================================
#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attr: *mut core::ffi::c_void, name: *const u16) -> *mut core::ffi::c_void;
    fn SetInformationJobObject(job: *mut core::ffi::c_void, class: i32,
                               info: *mut core::ffi::c_void, len: u32) -> i32;
    fn AssignProcessToJobObject(job: *mut core::ffi::c_void, proc_: *mut core::ffi::c_void) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut core::ffi::c_void;
}
#[repr(C)]
#[derive(Default)]
struct JobBasicLimit {
    per_process_user_time: i64, per_job_user_time: i64,
    limit_flags: u32, min_working_set: usize, max_working_set: usize,
    active_process_limit: u32, affinity: usize, priority_class: u32, scheduling_class: u32,
}
#[repr(C)]
#[derive(Default)]
struct JobExtendedLimit {
    basic: JobBasicLimit,
    io_read_ops: u64, io_write_ops: u64, io_other_ops: u64,
    io_read_bytes: u64, io_write_bytes: u64, io_other_bytes: u64,
    process_memory_limit: usize, job_memory_limit: usize,
    peak_process_memory: usize, peak_job_memory: usize,
}

fn job() -> isize {
    static J: OnceLock<isize> = OnceLock::new();
    *J.get_or_init(|| unsafe {
        let h = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
        if h.is_null() { return 0; }
        let mut info = JobExtendedLimit::default();
        info.basic.limit_flags = 0x0000_2000; // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        SetInformationJobObject(h, 9 /* ExtendedLimitInformation */,
            &mut info as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<JobExtendedLimit>() as u32);
        h as isize
    })
}

// هر بچه‌ای که می‌سازیم را داخلِ Job بگذار تا با اپ بمیرد
fn adopt(pid: u32) {
    let j = job();
    if j == 0 { return; }
    unsafe {
        // PROCESS_SET_QUOTA | PROCESS_TERMINATE
        let p = OpenProcess(0x0100 | 0x0001, 0, pid);
        if !p.is_null() {
            AssignProcessToJobObject(j as *mut _, p);
            CloseHandle(p);
        }
    }
}

// ---------- لاگِ پشت‌صحنه ----------
fn logs() -> &'static Mutex<Vec<String>> {
    static L: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(Vec::new()))
}
pub fn log(msg: impl Into<String>) {
    let secs = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0) + 3 * 3600 + 30 * 60) % 86400; // وقتِ ایران
    let line = format!("{:02}:{:02}:{:02}  {}", secs / 3600, (secs / 60) % 60, secs % 60, msg.into());
    // لاگ را روی دیسک هم بنویس تا اگر پنجره بسته شد/سوئیچ کردیم، علتِ خطا از دست نرود.
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true)
        .open(app_data_dir().join("shabgard.log")) { use std::io::Write; let _ = writeln!(f, "{line}"); }
    let mut l = logs().lock().unwrap();
    l.push(line);
    let n = l.len();
    // سقفِ حافظه: اپ ساعت‌ها در سینی می‌ماند و هر اتصال/سوئیچ چند خط لاگ می‌نویسد.
    // قبلاً ۳۰۰ خط بود و خطاهای مهم سریع از لاگ بیرون می‌افتادند؛ حالا ۱۲۰۰ خط
    // (حافظه‌اش ناچیز است) و از ۱۵۰۰ به بعد یک‌جا ۵۰۰ خطِ قدیمی حذف می‌شود.
    if n > 1500 { l.drain(0..n - 1000); }
}
pub fn get_log() -> Vec<String> { logs().lock().unwrap().clone() }
// stderr/stdoutِ هسته (xray/sing-box) را در فایل بریز — خطاهای واقعیِ اتصال (بدونِ این،
// «accepted» لاگ می‌شد ولی دلیلِ نرسیدن به سرور هیچ‌جا دیده نمی‌شد).
//
// ⚠️ قبلاً خودِ هسته با Stdio::from(file) مستقیم روی core.err.log می‌نوشت؛ یعنی هر
// خط یک writeِ سیستمیِ بدونِ بافر. xray وقتی قاعدهٔ per-app دارد روی *هر* اتصال یک
// خط [Error] «Unables to find local process name» می‌نویسد → هر بار باز شدنِ یک
// صفحه = ده‌ها syscallِ دیسک (در ۱.۰.۰ اصلاً stderr خروجی نداشت). حالا با پایپ +
// یک نخِ تخلیه و بافر نوشته می‌شود و همان خط‌های تکراری دور ریخته می‌شوند.
// (پایپِ تخلیه‌نشده پر می‌شد و کلِ هسته را قفل می‌کرد — پس تخلیه اجباری است.)
fn attach_core_log(child: &mut Child) {
    use std::io::{BufRead, BufReader, Write};
    let mut streams: Vec<Box<dyn std::io::Read + Send>> = Vec::new();
    if let Some(o) = child.stdout.take() { streams.push(Box::new(o)); }
    if let Some(e) = child.stderr.take() { streams.push(Box::new(e)); }
    for s in streams {
        std::thread::spawn(move || {
            let p = app_data_dir().join("core.err.log");
            let _ = std::fs::create_dir_all(app_data_dir());
            // سقفِ حجم: اپ ساعت‌ها در سینی می‌ماند و لاگِ هسته نباید بی‌نهایت رشد کند
            if std::fs::metadata(&p).map(|m| m.len() > 4_000_000).unwrap_or(false) {
                let _ = std::fs::remove_file(&p);
            }
            let Ok(f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) else { return };
            let mut w = std::io::BufWriter::new(f);
            let mut pending = 0u32;
            for line in BufReader::new(s).lines().map_while(|l| l.ok()) {
                // جست‌وجوی processِ هر اتصال روی ویندوز همیشه موفق نیست؛ این خط‌ها
                // فقط دیسک را می‌خورند و هیچ اطلاعاتی برای کاربر ندارند.
                if line.contains("Unables to find local process name") { continue; }
                if writeln!(w, "{line}").is_err() { break; }
                pending += 1;
                if pending >= 32 { let _ = w.flush(); pending = 0; }
            }
            let _ = w.flush();
        });
    }
}

// آخرین خطاهای هسته — برای اینکه «همه صفر شدند» یک دلیلِ خوانا داشته باشد
fn core_err_tail(max_lines: usize) -> String {
    let Ok(t) = std::fs::read_to_string(app_data_dir().join("core.err.log")) else { return String::new() };
    let mut lines: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() { return String::new(); }
    let start = lines.len().saturating_sub(max_lines);
    lines.drain(..start);
    let mut s = lines.join(" | ");
    if s.len() > 700 { s.truncate(700); s.push('…'); }
    s
}

static BIN_DIR: OnceLock<PathBuf> = OnceLock::new();
pub fn set_bin_dir(p: PathBuf) { let _ = BIN_DIR.set(p); }
// همهٔ پوشه‌هایی که ممکن است هسته‌ها (xray/sing-box) آن‌جا باشند.
// نسخهٔ نصبی: resource_dir/binaries — نسخهٔ پورتابل: کنارِ exe یا data/binaries
fn bin_search_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec![];
    if let Some(d) = BIN_DIR.get() { v.push(d.clone()); }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("binaries"));
            v.push(dir.to_path_buf());
            v.push(dir.join("resources").join("binaries"));
            v.push(dir.join("data").join("binaries"));
            if let Some(up) = dir.parent() { v.push(up.join("binaries")); }
        }
    }
    v.push(app_data_dir().join("binaries"));
    v
}
// فقط «وجود» کافی نیست: وقتی GitHub مسدود است معمولاً یک صفحهٔ HTMLِ خطا با همان
// نام ذخیره می‌شود (چند کیلوبایت). پس حجمِ حداقلی هم چک می‌شود.
fn min_size(name: &str) -> u64 {
    if name.to_lowercase().ends_with(".exe") { 1_000_000 } else { 50_000 }
}
fn core_exists(name: &str) -> bool {
    let min = min_size(name);
    bin_search_dirs().iter().any(|d| {
        d.join(name).metadata().map(|m| m.is_file() && m.len() >= min).unwrap_or(false)
    })
}
fn bin(name: &str) -> PathBuf {
    let min = min_size(name);
    for d in bin_search_dirs() {
        let p = d.join(name);
        if p.metadata().map(|m| m.is_file() && m.len() >= min).unwrap_or(false) { return p; }
    }
    // ⚠️ قبلاً اینجا مسیرِ *زمانِ کامپایل* (CARGO_MANIFEST_DIR) برگردانده می‌شد؛
    // یعنی داخلِ exe مسیرِ کامپیوترِ من هاردکد می‌شد و روی سیستمِ هر کسِ دیگری
    // وجود نداشت → هسته اجرا نمی‌شد و همهٔ تست‌ها بی‌صدا شکست می‌خوردند.
    // حالا آخرین گزینه پوشهٔ دادهٔ خودِ اپ است (همان‌جا که install_cores می‌ریزد).
    app_data_dir().join("binaries").join(name)
}

// ── دانلودِ هسته‌ها در زمانِ اجرا ──
// نصاب هسته‌ها را از GitHub می‌گیرد؛ اگر شبکه اجازه نداد (ایران: مکرر) یا نصب
// نیمه‌کاره بماند، کاربر بدونِ این هیچ‌وقت سروری پیدا نمی‌کند. اینجا همان دانلود
// داخلِ خودِ اپ انجام می‌شود (با آینه) تا کاربر گیر نکند.
const XRAY_ZIP: &str = "https://github.com/XTLS/Xray-core/releases/download/v26.11.9/Xray-windows-64.zip";
const SINGBOX_ZIP: &str = "https://github.com/SagerNet/sing-box/releases/download/v1.13.19/sing-box-1.13.19-windows-amd64.zip";
const WINTUN_ZIP: &str = "https://www.wintun.net/builds/wintun-0.14.1.zip";

// پراکسیِ سیستم اگر روشن است (v2rayN و …). تجربه: دانلودِ مستقیم از GitHub از ایران
// ~۵۰KB/s است (یک zipِ ۱۶MB = ۵ دقیقه) ولی از داخلِ تونلِ خودِ کاربر چند برابر سریع‌تر.
fn sys_proxy_url() -> Option<String> {
    let en = reg_query("ProxyEnable");
    if !(en.contains("0x1") || en.trim() == "1") { return None; }
    let s = reg_query("ProxyServer");
    let s = s.trim();
    if s.is_empty() { return None; }
    // مقدار می‌تواند "127.0.0.1:10808" یا "http=127.0.0.1:10808;https=..." باشد
    let host = s.split(';').next().unwrap_or(s);
    let host = host.rsplit('=').next().unwrap_or(host).trim();
    if host.is_empty() { return None; }
    Some(if host.starts_with("http") { host.to_string() } else { format!("http://{host}") })
}

fn download_file(url: &str, dest: &std::path::Path, min_bytes: u64, progress: Option<&dyn Fn(u64, Option<u64>)>) -> Result<u64, String> {
    // ⚠️ قبلاً timeout(240s) روی *کلِ* درخواست بود؛ دانلودِ کند وسطِ راه کشته می‌شد
    // و کاربر پیامِ «دانلود نشد» می‌گرفت. الان تایم‌اوت‌ها مرحله‌ای‌اند (اتصال/خواندن)
    // و یک سقفِ زمانیِ کلی برای کلِ تلاش‌ها داریم.
    let deadline = Instant::now() + Duration::from_secs(420);
    let mut last = String::from("تلاش نشد");
    let proxies: Vec<Option<String>> = sys_proxy_url().map(|p| vec![Some(p)]).unwrap_or_default();
    let proxies: Vec<Option<String>> = proxies.into_iter().chain(std::iter::once(None)).collect();
    for mirror in ["", "https://gh-proxy.com/", "https://ghproxy.net/"] {
        for px in &proxies {
            if Instant::now() >= deadline { last = "از حدِ زمانی گذشت".into(); break; }
            let full = format!("{mirror}{url}");
            let mut b = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout_read(Duration::from_secs(60))
                .timeout_write(Duration::from_secs(30));
            if let Some(p) = px { if let Ok(pr) = ureq::Proxy::new(p) { b = b.proxy(pr); } }
            let t0 = Instant::now();
            let Ok(r) = b.build().get(&full).set("User-Agent", "Mozilla/5.0").call() else {
                last = format!("اتصال برقرار نشد ({})", if mirror.is_empty() { "مستقیم" } else { mirror });
                continue;
            };
            let Ok(mut f) = std::fs::File::create(dest) else { last = "نوشتنِ فایل نشد".into(); continue };
            // اندازهٔ کل (اگر سرور فرستاد) برای نمایشِ درصدِ دانلود
            let total: Option<u64> = r.header("Content-Length")
                .and_then(|s| s.parse().ok());
            let mut reader = r.into_reader();
            let mut downloaded: u64 = 0;
            let mut buf = [0u8; 65536];
            let mut read_err: Option<String> = None;
            loop {
                match std::io::Read::read(&mut reader, &mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if std::io::Write::write_all(&mut f, &buf[..n]).is_err() {
                            read_err = Some("نوشتنِ فایل نشد".into()); break;
                        }
                        downloaded += n as u64;
                        if let Some(cb) = progress { cb(downloaded, total); }
                    }
                    Err(e) => { read_err = Some(format!("قطع شد: {e}")); break; }
                }
            }
            if let Some(e) = read_err {
                last = e;
                continue;
            }
            if downloaded >= min_bytes {
                log(format!("دانلود شد: {:.1}MB از {} در {:.0}s", downloaded as f64 / 1e6,
                    if mirror.is_empty() { "GitHub" } else { mirror }, t0.elapsed().as_secs_f64()));
                return Ok(downloaded);
            }
            last = format!("فایلِ ناقص/خطا ({downloaded} بایت)");
        }
    }
    Err(format!("دانلود نشد — {last}"))
}

fn unzip_to(zip: &std::path::Path, out: &std::path::Path) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(out);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let cmd = format!("Expand-Archive -Force -LiteralPath '{}' -DestinationPath '{}'",
                      zip.display(), out.display());
    let st = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &cmd])
        .creation_flags(NOWIN).output().map_err(|e| e.to_string())?;
    if !st.status.success() {
        let err = String::from_utf8_lossy(&st.stderr);
        return Err(err.lines().last().unwrap_or("بازکردنِ بسته نشد").to_string());
    }
    Ok(())
}

// prefer: اگر چند فایلِ هم‌نام در بسته بود (مثلِ wintun که هم x86 دارد هم amd64)
// مسیری را ترجیح بده که این کلمه را دارد — وگرنه نسخهٔ اشتباه کپی می‌شد.
fn find_file(dir: &std::path::Path, name: &str, prefer: &str) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    let mut any: Option<PathBuf> = None;
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p); }
            else if p.file_name().map(|n| n.eq_ignore_ascii_case(name)).unwrap_or(false) {
                if prefer.is_empty() || p.to_string_lossy().to_lowercase().contains(prefer) { return Some(p); }
                if any.is_none() { any = Some(p); }
            }
        }
    }
    any
}

// پوششِ ساده برای بسته‌های هسته (حداقلِ ۵۰۰KB)
fn download_zip(url: &str, dest: &std::path::Path) -> Result<(), String> {
    download_file(url, dest, 500_000, None).map(|_| ())
}

pub fn install_cores() -> Result<String, String> {
    let dir = app_data_dir().join("binaries");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = std::env::temp_dir().join("shabgard_cores");
    let _ = std::fs::create_dir_all(&tmp);
    let need = missing_cores();
    let mut done: Vec<&str> = Vec::new();

    if need.iter().any(|m| m == "xray") {
        log("دانلودِ xray… (می‌تواند چند دقیقه طول بکشد)");
        let zip = tmp.join("xray.zip");
        download_zip(XRAY_ZIP, &zip)?;
        let ex = tmp.join("xrayex");
        unzip_to(&zip, &ex)?;
        let xr = find_file(&ex, "xray.exe", "").ok_or("xray.exe در بسته نبود")?;
        std::fs::copy(&xr, dir.join("xray.exe")).map_err(|e| e.to_string())?;
        if let Some(geo) = find_file(&ex, "geoip.dat", "") { let _ = std::fs::copy(geo, dir.join("geoip.dat")); }
        done.push("xray");
    }
    if need.iter().any(|m| m == "sing-box") {
        log("دانلودِ sing-box…");
        let zip = tmp.join("sb.zip");
        download_zip(SINGBOX_ZIP, &zip)?;
        let ex = tmp.join("sbex");
        unzip_to(&zip, &ex)?;
        let sb = find_file(&ex, "sing-box.exe", "amd64").ok_or("sing-box.exe در بسته نبود")?;
        std::fs::copy(&sb, dir.join("sing-box.exe")).map_err(|e| e.to_string())?;
        done.push("sing-box");
    }
    // wintun فقط برای TUN؛ شکستش مانعِ بقیه نشود
    if !dir.join("wintun.dll").exists() {
        let wz = tmp.join("wintun.zip");
        if download_zip(WINTUN_ZIP, &wz).is_ok() && unzip_to(&wz, &tmp.join("wt")).is_ok() {
            if let Some(d) = find_file(&tmp.join("wt"), "wintun.dll", "amd64") { let _ = std::fs::copy(d, dir.join("wintun.dll")); }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    let still = missing_cores();
    if still.is_empty() {
        log("✅ هسته‌ها نصب/تأیید شدند");
        Ok(if done.is_empty() { "همه نصب بودند".to_string() } else { done.join(" + ") })
    } else {
        Err(format!("نصب نشد — این‌ها هنوز نیستند: {}", still.join(", ")))
    }
}
fn log_missing_core(name: &str) {
    let dirs: Vec<String> = bin_search_dirs().iter().take(4).map(|d| d.to_string_lossy().to_string()).collect();
    log(format!("❌ {name} پیدا نشد — تست ممکن نیست. فایل را در یکی از این پوشه‌ها بگذار: {}", dirs.join(" | ")));
}

// ---------- کمک‌ها ----------
fn b64_safe(s: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let t = s.trim().replace('-', "+").replace('_', "/");
    let t = format!("{}{}", t, "=".repeat((4 - t.len() % 4) % 4));
    base64::engine::general_purpose::STANDARD.decode(t).ok()
}
fn b64_str(s: &str) -> String {
    if let Some(v) = b64_safe(s) { return String::from_utf8_lossy(&v).into_owned(); }
    // فرمتِ ساب‌های تلگرامی: چند بلوکِ base64 که با پدینگِ خودشان («=») به هم چسبیده‌اند
    // و newline ندارند. دیکودِ یکجا خطا می‌دهد (= وسطِ رشته)، پس بلوک‌بلوک می‌گیریم.
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_whitespace() { continue; }
        if c == '=' {
            if !cur.is_empty() {
                if let Some(mut v) = b64_safe(&cur) { out.append(&mut v); out.push(b'\n'); }
                cur.clear();
            }
        } else { cur.push(c); }
    }
    if !cur.is_empty() { if let Some(mut v) = b64_safe(&cur) { out.append(&mut v); } }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_qs(q: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for pair in q.split('&') {
        if pair.is_empty() { continue; }
        let mut it = pair.splitn(2, '=');
        let k = it.next().unwrap_or("").to_string();
        let v = it.next().unwrap_or("");
        m.insert(k, urlencoding::decode(v).map(|c| c.into_owned()).unwrap_or_else(|_| v.to_string()));
    }
    m
}
fn g<'a>(m: &'a HashMap<String, String>, k: &str) -> &'a str { m.get(k).map(|s| s.as_str()).unwrap_or("") }

fn stream_settings(net: &str, sec: &str, p: &HashMap<String, String>, host: &str, sni_default: &str) -> Value {
    let net = if net.is_empty() { "tcp" } else { net };
    let mut ss = json!({ "network": net });
    let sec = sec.to_lowercase();
    // اثرِ انگشتِ TLS: اگر کانفیگ نداشت، پیش‌فرض chrome — تا مثلِ مرورگرِ واقعی باشد و
    // Cloudflare (Claude/سایت‌های محافظت‌شده) بلاک نکند. (این کاری است که v2rayN می‌کند.)
    let fp = if g(p, "fp").is_empty() { "chrome" } else { g(p, "fp") };
    if sec == "tls" || sec == "xtls" {
        ss["security"] = json!("tls");
        let mut tls = json!({ "fingerprint": fp });
        let sni = if !g(p, "sni").is_empty() { g(p, "sni") } else if !g(p, "host").is_empty() { g(p, "host") } else { sni_default };
        if !sni.is_empty() { tls["serverName"] = json!(sni); }
        if !g(p, "alpn").is_empty() { tls["alpn"] = json!(g(p, "alpn").split(',').collect::<Vec<_>>()); }
        // بلیتِ نشستِ TLS: برخلافِ ۱.۰.۰، اتصال‌های بعدی به همان سرور دستِ‌دهیِ کامل
        // نمی‌خواهند → یک RTT کامل کمتر به ازای هر اتصالِ تازه (روی سرورِ دور
        // ۱۵۰–۲۵۰ms). دقیقاً همان چیزی که «باز شدنِ صفحه» را کند می‌کند.
        tls["enableSessionResumption"] = json!(true);
        // allowInsecure/insecure از لینک پذیرفته نمی‌شود؛ اعتبارسنجیِ گواهی اجباری است.
        ss["tlsSettings"] = tls;
    } else if sec == "reality" {
        ss["security"] = json!("reality");
        let mut r = json!({ "fingerprint": fp });
        let sni = if !g(p, "sni").is_empty() { g(p, "sni") } else { sni_default };
        if !sni.is_empty() { r["serverName"] = json!(sni); }
        if !g(p, "pbk").is_empty() { r["publicKey"] = json!(g(p, "pbk")); }
        if !g(p, "sid").is_empty() { r["shortId"] = json!(g(p, "sid")); }
        if !g(p, "spx").is_empty() { r["spiderX"] = json!(g(p, "spx")); }
        ss["realitySettings"] = r;
    } else {
        ss["security"] = json!("none");
    }
    match net {
        "ws" => {
            let mut w = json!({});
            if !g(p, "path").is_empty() { w["path"] = json!(g(p, "path")); }
            let h = if !g(p, "host").is_empty() { g(p, "host") } else { host };
            if !h.is_empty() { w["headers"] = json!({ "Host": h }); }
            ss["wsSettings"] = w;
        }
        "grpc" => {
            let sn = if !g(p, "serviceName").is_empty() { g(p, "serviceName") } else { g(p, "path") };
            let mut gg = json!({ "serviceName": sn });
            if g(p, "mode") == "multi" { gg["multiMode"] = json!(true); }
            ss["grpcSettings"] = gg;
        }
        "h2" | "http" => {
            ss["network"] = json!("http");
            let mut hh = json!({});
            if !g(p, "path").is_empty() { hh["path"] = json!(g(p, "path")); }
            let h = if !g(p, "host").is_empty() { g(p, "host") } else { host };
            if !h.is_empty() { hh["host"] = json!([h]); }
            ss["httpSettings"] = hh;
        }
        // XHTTP — ترنسپورتِ جدیدِ xray («بعد از REALITY»): ترافیک پشت CDN قایم می‌شود.
        // پارامترهای لینک: mode (auto/packet-up/stream-up/stream-one)، host، path،
        // extra (XMUX و downloadSettings در لینک‌های کامل)
        "xhttp" | "splithttp" => {
            ss["network"] = json!("xhttp");
            let mut xh = json!({});
            if !g(p, "path").is_empty() { xh["path"] = json!(g(p, "path")); }
            let h = if !g(p, "host").is_empty() { g(p, "host") } else { host };
            if !h.is_empty() { xh["host"] = json!(h); }
            let m = g(p, "mode");
            if !m.is_empty() && m != "auto" { xh["mode"] = json!(m); }
            if !g(p, "xmuxMaxConcurrency").is_empty() {
                xh["xmux"] = json!({ "maxConcurrency": g(p, "xmuxMaxConcurrency"),
                                     "maxConnections": g(p, "xmuxMaxConnections"),
                                     "cMaxReuseTimes": g(p, "xmuxCMaxReuseTimes") });
            }
            ss["xhttpSettings"] = xh;
        }
        "tcp" => {
            if g(p, "headerType") == "http" {
                let h = if !g(p, "host").is_empty() { g(p, "host") } else { host };
                ss["tcpSettings"] = json!({ "header": { "type": "http", "request": { "headers": { "Host": [h] } } } });
            }
        }
        _ => {}
    }
    ss
}

pub fn link_to_outbound(link: &str) -> Option<Value> {
    let low = link.to_lowercase();
    if low.starts_with("vmess://") {
        let j: Value = serde_json::from_str(&b64_str(&link[8..])).ok()?;
        let add = j.get("add")?.as_str()?.to_string();
        let port: u64 = j.get("port").and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))?;
        if add.is_empty() || port == 0 { return None; }
        let net = j.get("net").and_then(|v| v.as_str()).unwrap_or("tcp");
        let tlsv = j.get("tls").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        let sec = if tlsv == "tls" || tlsv == "reality" { "tls" } else { "none" };
        let gs = |k: &str| j.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let mut p = HashMap::new();
        for (a, b) in [("path", gs("path")), ("host", gs("host")), ("sni", gs("sni")),
            ("serviceName", gs("path")), ("headerType", gs("type")), ("alpn", gs("alpn")), ("fp", gs("fp"))] { p.insert(a.to_string(), b); }
        let aid: u64 = j.get("aid").and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))).unwrap_or(0);
        let scy = gs("scy"); let scy = if scy.is_empty() { "auto".into() } else { scy };
        return Some(json!({
            "protocol": "vmess", "tag": "proxy",
            "settings": { "vnext": [{ "address": add, "port": port,
                "users": [{ "id": j.get("id")?.as_str()?, "alterId": aid, "security": scy }] }] },
            "streamSettings": stream_settings(net, sec, &p, &gs("host"), &add)
        }));
    }
    if low.starts_with("vless://") {
        let u = url::Url::parse(link).ok()?;
        let uid = u.username(); let add = u.host_str()?.to_string(); let port = u.port()?;
        if uid.is_empty() { return None; }
        let p = parse_qs(u.query().unwrap_or(""));
        let mut user = json!({ "id": uid, "encryption": if g(&p,"encryption").is_empty() {"none"} else {g(&p,"encryption")} });
        if !g(&p, "flow").is_empty() { user["flow"] = json!(g(&p, "flow")); }
        return Some(json!({
            "protocol": "vless", "tag": "proxy",
            "settings": { "vnext": [{ "address": add, "port": port, "users": [user] }] },
            "streamSettings": stream_settings(if g(&p,"type").is_empty(){"tcp"}else{g(&p,"type")},
                if g(&p,"security").is_empty(){"none"}else{g(&p,"security")}, &p, g(&p,"host"), &add)
        }));
    }
    if low.starts_with("trojan://") {
        let u = url::Url::parse(link).ok()?;
        let pwd = urlencoding::decode(u.username()).map(|c| c.into_owned()).unwrap_or_default();
        let add = u.host_str()?.to_string(); let port = u.port()?;
        if pwd.is_empty() { return None; }
        let p = parse_qs(u.query().unwrap_or(""));
        return Some(json!({
            "protocol": "trojan", "tag": "proxy",
            "settings": { "servers": [{ "address": add, "port": port, "password": pwd }] },
            "streamSettings": stream_settings(if g(&p,"type").is_empty(){"tcp"}else{g(&p,"type")},
                if g(&p,"security").is_empty(){"tls"}else{g(&p,"security")}, &p, g(&p,"host"), &add)
        }));
    }
    if low.starts_with("ss://") {
        let body = link[5..].split('#').next().unwrap_or("");
        let (method, password, add, port);
        if let Some(idx) = body.find('@') {
            let mut userinfo = body[..idx].to_string();
            let hostpart = body[idx + 1..].split('?').next().unwrap_or("").to_string();
            if !userinfo.contains(':') { userinfo = b64_str(&userinfo); }
            let mut mi = userinfo.splitn(2, ':');
            method = mi.next()?.to_string(); password = mi.next()?.to_string();
            let hp = hostpart.rsplit_once(':')?; add = hp.0.to_string();
            port = hp.1.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().ok()?;
        } else {
            let dec = b64_str(body);
            let (ui, hp) = dec.split_once('@')?;
            let mut mi = ui.splitn(2, ':'); method = mi.next()?.to_string(); password = mi.next()?.to_string();
            let hp2 = hp.rsplit_once(':')?; add = hp2.0.to_string();
            port = hp2.1.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().ok()?;
        }
        let _: u16 = port;
        return Some(json!({
            "protocol": "shadowsocks", "tag": "proxy",
            "settings": { "servers": [{ "address": add, "port": port, "method": method, "password": password }] },
            "streamSettings": { "network": "tcp" }
        }));
    }
    None
}

pub fn host_port_of(link: &str) -> Option<(String, u16)> {
    if let Some(ob) = link_to_outbound(link) {
        let s = &ob["settings"];
        if let Some(node) = s.get("vnext").or_else(|| s.get("servers")).and_then(|a| a.get(0)) {
            if let (Some(h), Some(p)) = (node.get("address").and_then(|v| v.as_str()),
                                         node.get("port").and_then(|v| v.as_u64())) {
                return Some((h.to_string(), p as u16));
            }
        }
    }
    // fallback: پروتکل‌های URL-form که xray پارس نمی‌کند (hysteria2/tuic)
    if let Ok(u) = url::Url::parse(link) {
        if let (Some(h), Some(p)) = (u.host_str(), u.port()) { return Some((h.to_string(), p)); }
    }
    None
}

pub fn remark_of(link: &str) -> String {
    if is_wireguard(link) { if let Some(n) = wg_name(link) { return n; } }
    if let Some(idx) = link.find('#') {
        let r = urlencoding::decode(&link[idx + 1..]).map(|c| c.into_owned()).unwrap_or_default();
        if !r.trim().is_empty() { return r.trim().to_string(); }
    }
    host_port_of(link).map(|(h, p)| format!("{h}:{p}")).unwrap_or_else(|| link.chars().take(40).collect())
}

// ---------- شبکه ----------
pub fn fetch_text(u: &str) -> Option<String> {
    // ۸ ثانیه کافی است و منابع موازی‌اند؛ قبلاً یک منبعِ کند (مثلاً raw.github روی
    // نتِ ایران) با تایم‌اوتِ ۲۰ ثانیه کلِ بارگذاریِ لیست را عقب می‌انداخت.
    let resp = ureq::get(u).set("User-Agent", "Mozilla/5.0").timeout(Duration::from_secs(8)).call().ok()?;
    resp.into_string().ok()
}

// هسته‌های لازم نصب هستند؟ نصاب آن‌ها را از GitHub دانلود می‌کند؛ اگر شبکه اجازه نداد
// فایل‌ها خالی می‌مانند و همهٔ تست‌ها بی‌صدا -1 می‌شوند (همان «هیچ سروری پیدا نشد»).
// ── هسته‌های توکار (داخلِ خودِ exe) ───────────────────────────────────────────
// قبلاً هسته‌ها فقط به‌عنوان resource کنارِ اپ نصب می‌شدند؛ اگر نصاب/شبکه نمی‌گذاشت،
// اپ بدونِ هسته می‌ماند و «هیچ سروری» پیدا نمی‌کرد. حالا هر پنج فایل داخلِ باینری
// هستند و اولین اجرا در پوشهٔ دادهٔ اپ نوشته می‌شوند — تک‌فایلِ کامل، بدونِ دانلود.
const EMBED_CORES: [(&str, &[u8]); 5] = [
    ("xray.exe", include_bytes!("../binaries/xray.exe")),
    ("sing-box.exe", include_bytes!("../binaries/sing-box.exe")),
    ("geoip.dat", include_bytes!("../binaries/geoip.dat")),
    ("wintun.dll", include_bytes!("../binaries/wintun.dll")),
    ("relay.exe", include_bytes!("../binaries/relay.exe")),
];

pub fn ensure_cores() {
    let dir = app_data_dir().join("binaries");
    let _ = std::fs::create_dir_all(&dir);
    let mut wrote = 0;
    for (name, data) in EMBED_CORES {
        let p = dir.join(name);
        let same = std::fs::metadata(&p)
            .map(|m| m.is_file() && m.len() == data.len() as u64)
            .unwrap_or(false);
        if same { continue; }
        // اول .tmp بعد rename — اگر وسطِ نوشتن بسته شود، فایلِ نصفه جای اصلی نمی‌نشیند
        let tmp = dir.join(format!("{name}.tmp"));
        if std::fs::write(&tmp, data).is_ok() && std::fs::rename(&tmp, &p).is_ok() {
            wrote += 1;
            log(format!("هستهٔ توکار نصب شد: {name} ({:.1}MB)", data.len() as f64 / 1e6));
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    if wrote > 0 { log("✅ هسته‌های توکار آماده شدند"); }
}

pub fn missing_cores() -> Vec<String> {
    let mut v = Vec::new();
    if !core_exists("xray.exe") { v.push("xray".to_string()); }
    if !core_exists("sing-box.exe") { v.push("sing-box".to_string()); }
    v
}

#[derive(Serialize, Clone)]
pub struct NetInfo { pub isp: String, pub ip: String, pub cc: String, pub country: String }

// اسمِ خامِ ISP را به نامِ آشنای فارسی (شبکه‌های ایران) تبدیل می‌کند.
fn friendly_isp(isp: &str) -> String {
    let l = isp.to_lowercase();
    // نکته: چند اپراتور روی شبکه‌ی مشترک‌اند (MVNO)؛ برچسبِ ترکیبی می‌دهیم چون کانفیگ‌های
    // کارآمدشان یکی است — سامانتل روی رایتل، شاتل‌موبایل/اپتل روی همراه‌اول.
    let table: &[(&[&str], &str)] = &[
        (&["rightel", "samantel", "saman tel", "sindad"], "رایتل / سامانتل"),
        (&["mci", "mobile communication company", "hamrah", "hamrahe aval",
           "shatel mobile", "shatelmobile", "aptel"], "همراه اول"),
        (&["irancell", "mtn"], "ایرانسل"),
        (&["telecommunication company of iran", "tci", "mokhaberat", "data communication",
           "iran telecommunication"], "مخابرات"),
        (&["asiatech", "asia tech"], "آسیاتک"),
        (&["parsonline", "pars online"], "پارس‌آنلاین"),
        (&["respina"], "رسپینا"),
        (&["mobin net", "mobinnet", "mobin"], "مبین‌نت"),
        (&["hiweb", "aria shatel", "aria eshatel"], "های‌وب"),
        (&["shatel"], "شاتل"),
        (&["zitel"], "زیتل"),
        (&["datak"], "داتک"),
        (&["fanava", "fanap"], "فن‌آوا"),
        (&["sabanet", "sabaidc"], "صبانت"),
        (&["afranet"], "افرانت"),
        (&["pishgaman"], "پیشگامان"),
        (&["arvan"], "آروان"),
        (&["cloudflare"], "کلادفلر"),
    ];
    for (keys, name) in table {
        if keys.iter().any(|k| l.contains(k)) { return name.to_string(); }
    }
    isp.to_string() // ناشناخته → همان اسمِ خام
}

// نتِ کاربر را تشخیص می‌دهد (چند سرویسِ HTTPS با fallback چون بعضی از ایران فیلترند).
pub fn detect_net() -> NetInfo {
    let urls = [
        "https://api.ip.sb/geoip",
        "https://ipwho.is/",
        "http://ip-api.com/json/?fields=query,isp,org,countryCode,country",
    ];
    for url in urls {
        let Some(txt) = fetch_text(url) else { continue };
        let Ok(j) = serde_json::from_str::<Value>(&txt) else { continue };
        let ip = j["ip"].as_str().or_else(|| j["query"].as_str()).unwrap_or("").to_string();
        let isp_raw = j["isp"].as_str()
            .or_else(|| j["connection"]["isp"].as_str())
            .or_else(|| j["organization"].as_str())
            .or_else(|| j["connection"]["org"].as_str())
            .or_else(|| j["org"].as_str())
            .unwrap_or("");
        if isp_raw.is_empty() { continue; } // فقط منبعی که واقعاً ISP داد
        let cc = j["country_code"].as_str().or_else(|| j["countryCode"].as_str()).or_else(|| j["country"].as_str()).unwrap_or("").to_string();
        let country = j["country"].as_str().or_else(|| j["country_name"].as_str()).unwrap_or("").to_string();
        let isp = if isp_raw.is_empty() { "نامشخص".to_string() } else { friendly_isp(isp_raw) };
        log(format!("نتِ تو: {} ({}) [خام: {}]", isp, ip, isp_raw));
        return NetInfo { isp, ip, cc: if cc.len() == 2 { cc } else { String::new() }, country };
    }
    log("تشخیصِ نت نشد (همه‌ی سرویس‌ها ناموفق)");
    NetInfo { isp: "نامشخص".into(), ip: String::new(), cc: String::new(), country: String::new() }
}

// ==========================================================================
//   تحلیل‌گرِ نت — می‌فهمد نتِ تو *چطور* فیلتر شده و چه چیزی روی آن بهتر کار می‌کند
//   نتیجه: هم فوراً در همین اپ استفاده می‌شود (انتخابِ نوعِ کانفیگِ درست)،
//   هم می‌تواند (بی‌نام) به گیت‌هاب برود تا سابِ مخصوصِ همان اپراتور ساخته شود.
// ==========================================================================
#[derive(Serialize, Clone, Default)]
pub struct NetProbe {
    pub isp: String,
    pub udp_dns: bool,      // آیا UDP اصلاً رد می‌شود؟ (DNS روی 53/udp)
    pub quic: bool,         // آیا QUIC/UDP-443 باز است؟ (شرطِ کارکردنِ hysteria2/tuic)
    pub tls_direct: bool,   // TLS مستقیم به یک سایتِ عادی
    pub sni_block: bool,    // آیا بر اساسِ SNI بلاک می‌کند؟ (نشانه‌ی DPI)
    pub dns_poison: bool,   // آیا DNS مسموم است؟
    pub ports: Vec<u16>,    // کدام پورت‌های بیرونی باز است
    pub cdn_ok: bool,       // آیا IPهای کلادفلر مستقیماً جواب می‌دهند
    pub advice: String,     // نتیجه‌گیریِ عملی (چه نوع کانفیگی برای این نت بهتر است)
}

fn tcp_reach(host: &str, port: u16, ms: u64) -> bool {
    let Ok(mut it) = std::net::ToSocketAddrs::to_socket_addrs(&format!("{host}:{port}")) else { return false };
    let Some(sa) = it.next() else { return false };
    TcpStream::connect_timeout(&sa, Duration::from_millis(ms)).is_ok()
}

// یک پرسشِ DNS خام روی UDP — هم «UDP رد می‌شود؟» را می‌گوید هم «جواب مسموم است؟»
fn dns_udp_query(server: &str, domain: &str) -> Option<Vec<std::net::Ipv4Addr>> {
    use std::net::UdpSocket;
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(2500))).ok()?;
    let mut q: Vec<u8> = vec![0x13, 0x37, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in domain.split('.') {
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    q.push(0);
    q.extend_from_slice(&[0, 1, 0, 1]); // A, IN
    sock.send_to(&q, (server, 53)).ok()?;
    let mut buf = [0u8; 512];
    let (n, _) = sock.recv_from(&mut buf).ok()?;
    if n < 12 { return None; }
    let answers = u16::from_be_bytes([buf[6], buf[7]]) as usize;
    // از انتهای سوال عبور کن
    let mut i = 12;
    while i < n && buf[i] != 0 { i += buf[i] as usize + 1; }
    i += 5;
    let mut ips = vec![];
    for _ in 0..answers {
        if i + 12 > n { break; }
        if buf[i] & 0xC0 == 0xC0 { i += 2; } else { while i < n && buf[i] != 0 { i += buf[i] as usize + 1; } i += 1; }
        if i + 10 > n { break; }
        let rtype = u16::from_be_bytes([buf[i], buf[i + 1]]);
        let rdlen = u16::from_be_bytes([buf[i + 8], buf[i + 9]]) as usize;
        i += 10;
        if rtype == 1 && rdlen == 4 && i + 4 <= n {
            ips.push(std::net::Ipv4Addr::new(buf[i], buf[i + 1], buf[i + 2], buf[i + 3]));
        }
        i += rdlen;
    }
    Some(ips)
}

// آیا QUIC (UDP/443) رد می‌شود؟ یک Initial packet خام می‌فرستیم و منتظرِ هر پاسخی می‌مانیم.
fn quic_reachable(ip: &str) -> bool {
    use std::net::UdpSocket;
    let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else { return false };
    let _ = sock.set_read_timeout(Some(Duration::from_millis(2200)));
    // بسته‌ی شبه-Initial؛ سرورِ واقعی معمولاً با Version Negotiation جواب می‌دهد
    let mut pkt = vec![0xC0, 0x00, 0x00, 0x00, 0x01, 0x08];
    pkt.extend_from_slice(&[0x11; 8]); // DCID
    pkt.push(0x00);                    // SCID len
    pkt.extend_from_slice(&[0x00, 0x44, 0x9E]);
    pkt.resize(1200, 0);               // QUIC حداقل ۱۲۰۰ بایت
    if sock.send_to(&pkt, (ip, 443)).is_err() { return false; }
    let mut buf = [0u8; 1500];
    sock.recv_from(&mut buf).is_ok()
}

// یک ClientHello با SNI مشخص می‌فرستد و می‌بیند دست‌دهی می‌شکند یا نه (تشخیصِ DPI روی SNI)
fn tls_sni_ok(host: &str) -> bool {
    let Ok(mut it) = std::net::ToSocketAddrs::to_socket_addrs(&format!("{host}:443")) else { return false };
    let Some(sa) = it.next() else { return false };
    let Ok(mut s) = TcpStream::connect_timeout(&sa, Duration::from_millis(3000)) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_millis(3000)));
    // ClientHello مینیمال با SNI
    let hb = host.as_bytes();
    let mut ext_sni = vec![0x00, 0x00];                                   // server_name
    let sni_body_len = hb.len() + 3;
    ext_sni.extend_from_slice(&((sni_body_len + 2) as u16).to_be_bytes());
    ext_sni.extend_from_slice(&(sni_body_len as u16).to_be_bytes());
    ext_sni.push(0x00);
    ext_sni.extend_from_slice(&(hb.len() as u16).to_be_bytes());
    ext_sni.extend_from_slice(hb);
    let exts = ext_sni;
    let mut hello = vec![0x03, 0x03];
    hello.extend_from_slice(&[0x42u8; 32]);   // random
    hello.push(0x00);                          // session id
    hello.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]); // cipher: TLS_AES_128_GCM
    hello.extend_from_slice(&[0x01, 0x00]);    // compression
    hello.extend_from_slice(&(exts.len() as u16).to_be_bytes());
    hello.extend_from_slice(&exts);
    let mut hs = vec![0x01, 0x00];
    hs.extend_from_slice(&((hello.len() >> 8) as u8).to_be_bytes());
    hs.push((hello.len() & 0xff) as u8);
    hs.extend_from_slice(&hello);
    let mut rec = vec![0x16, 0x03, 0x01];
    rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    rec.extend_from_slice(&hs);
    use std::io::Write;
    if s.write_all(&rec).is_err() { return false; }
    let mut buf = [0u8; 8];
    match s.read(&mut buf) {
        Ok(n) if n > 0 => buf[0] == 0x16,   // ServerHello = عبور کرد؛ RST/بسته‌شدن = بلاک
        _ => false,
    }
}

// نتِ کاربر را کامل تحلیل می‌کند (چند ثانیه طول می‌کشد، همه موازی)
pub fn analyze_net() -> NetProbe {
    let mut p = NetProbe::default();
    p.isp = detect_net().isp;

    // UDP: پرسشِ DNS به 8.8.8.8 (اگر جواب نیاید یعنی UDP بسته/محدود است)
    let g = dns_udp_query("8.8.8.8", "example.com");
    p.udp_dns = g.as_ref().map(|v| !v.is_empty()).unwrap_or(false);

    // مسمومیتِ DNS: دامنه‌ی معمولاً فیلترشده را از DNSِ خودِ ISP بپرس؛ IPِ ایرانی/۱۰.۱۰.۳۴.۳۴ = مسموم
    if let Some(ips) = dns_udp_query("8.8.8.8", "www.youtube.com") {
        p.dns_poison = ips.iter().any(|ip| {
            let o = ip.octets();
            o[0] == 10 || (o[0] == 127) || (o[0] == 0)   // 10.10.34.34 و مشابه = صفحه‌ی فیلترینگ
        });
    }

    p.quic = quic_reachable("1.1.1.1");
    p.tls_direct = tls_sni_ok("www.cloudflare.com");
    // اگر TLS عادی جواب بدهد ولی SNIِ فیلترشده نه → DPI روی SNI فعال است
    p.sni_block = p.tls_direct && !tls_sni_ok("www.youtube.com");
    p.cdn_ok = tcp_reach("104.16.132.229", 443, 2500);

    for port in [443u16, 80, 8443, 2053, 2087, 8080] {
        if tcp_reach("cloudflare.com", port, 2200) { p.ports.push(port); }
    }

    // نتیجه‌گیریِ عملی — کد می‌دهیم تا رابط هر زبانی را خودش بنویسد
    let mut a: Vec<&str> = vec![];
    if p.quic && p.udp_dns { a.push("udp_ok"); }
    else if p.udp_dns { a.push("udp_limited"); }
    else { a.push("udp_blocked"); }
    if p.sni_block { a.push("sni_dpi"); }
    if p.dns_poison { a.push("dns_poison"); }
    if !p.ports.contains(&443) { a.push("no_443"); }
    if p.cdn_ok { a.push("cdn_ok"); }
    p.advice = a.join(",");
    log(format!("تحلیلِ نت: UDP={} QUIC={} SNI-block={} DNS-poison={} پورت‌ها={:?}",
        p.udp_dns, p.quic, p.sni_block, p.dns_poison, p.ports));
    p
}

// game=true → اول از سابِ گیم بگیر (کم‌پینگ، کم‌جیتر، ترجیحاً hy2/tuic)، بعد بقیه
// کدِ کشور از پرچمِ ایموجی یا پسوندِ اسم — سمتِ سرور تا همه‌جا یکسان باشد
fn cc_of_name(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut i = 0;
    while i + 1 < chars.len() {
        let (a, b) = (chars[i] as u32, chars[i + 1] as u32);
        if (0x1F1E6..=0x1F1FF).contains(&a) && (0x1F1E6..=0x1F1FF).contains(&b) {
            let cc: String = [
                char::from_u32(a - 0x1F1E6 + 'A' as u32).unwrap_or('?'),
                char::from_u32(b - 0x1F1E6 + 'A' as u32).unwrap_or('?'),
            ].iter().collect();
            return cc;
        }
        i += 1;
    }
    String::new()
}

// ── آپدیتِ خودکار از GitHub Releases ────────────────────────────────────────
// نسخهٔ فعلی از env! CARGO_PKG_VERSION. ریپو با متغیرِ محیطی SHABGARD_REPO قابل
// تغییر است (پیش‌فرض برای buildهای عمومی) — بدونِ هاردکدِ هویت.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
fn update_repo() -> String {
    std::env::var("SHABGARD_REPO").unwrap_or_else(|_| "mrt0p0l/shabgard".into())
}

// آخرین نسخهٔ منتشرشده: tag باید شبیه v1.2.3 باشد → "1.2.3"
pub fn check_update() -> Result<Option<String>, String> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", update_repo());
    let resp = ureq::get(&url)
        .set("User-Agent", "Shabgard")
        .timeout(Duration::from_secs(10))
        .call().map_err(|e| e.to_string())?;
    let j: Value = resp.into_json().map_err(|e| e.to_string())?;
    let tag = j["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    if tag.is_empty() { return Ok(None); }
    // مقایسهٔ عددیِ هر بخش
    let newer = {
        let cur: Vec<u32> = APP_VERSION.split('.').filter_map(|s| s.parse().ok()).collect();
        let new: Vec<u32> = tag.split('.').filter_map(|s| s.parse().ok()).collect();
        new > cur
    };
    if newer { Ok(Some(tag)) } else { Ok(None) }
}

// یادداشتِ انتشارِ آخرین نسخه (برای نمایش در مودالِ آپدیت)
pub fn update_notes() -> String {
    let url = format!("https://api.github.com/repos/{}/releases/latest", update_repo());
    let resp = match ureq::get(&url).set("User-Agent", "Shabgard")
        .timeout(Duration::from_secs(10)).call() { Ok(r) => r, Err(_) => return String::new() };
    let j: Value = match resp.into_json() { Ok(v) => v, Err(_) => return String::new() };
    j["body"].as_str().unwrap_or("").to_string()
}

// ── بررسیِ امضای نصب‌کنندهٔ آپدیت ─────────────────────────────────────────
// ⚠️ قبلاً هر فایلی که در ریلیز جای «*setup.exe» می‌نشست بدونِ هیچ بررسی‌ای اجرا
// می‌شد: اکانتِ گیت‌هابِ compromised، جعلِ پاسخِ API یا دست‌کاریِ DNS → اجرای
// کدِ دلخواه روی همهٔ کاربران با یک کلیکِ «آپدیت». حالا نصاب باید امضای
// Authenticodeِ معتبر داشته باشد (زنجیره به یک CAِ موردِ اعتمادِ ویندوز برسد).
// با envِ زمانِ بیلد `SHABGARD_UPDATE_PUBLISHER="CN=..."` ناشر هم قفل می‌شود؛
// بدونِ آن هر ناشرِ معتبرِ CA پذیرفته است ولی فایلِ بی‌امضا/دست‌کاری‌شده نه.
const UPDATE_PUBLISHER: Option<&str> = option_env!("SHABGARD_UPDATE_PUBLISHER");

fn verify_update_signature(path: &std::path::Path) -> Result<String, String> {
    // از PowerShell استفاده می‌کنیم تا WinVerifyTrust از مخزنِ گواهیِ خودِ ویندوز
    // خوانده شود (بدونِ crate و unsafe) — همان نتیجه‌ای که کاربر در Properties می‌بیند.
    let p = path.display().to_string().replace('\'', "''");
    let script = format!(
        "$s = Get-AuthenticodeSignature -LiteralPath '{p}'; \
         if ($s.Status -ne 'Valid') {{ 'BAD=' + $s.Status }} else {{ 'OK=' + $s.SignerCertificate.Subject }}"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .creation_flags(NOWIN)
        .output()
        .map_err(|e| format!("بررسیِ امضا اجرا نشد: {e}"))?;
    let txt = String::from_utf8_lossy(&out.stdout);
    let line = txt.trim();
    if let Some(bad) = line.strip_prefix("BAD=") {
        return Err(match bad {
            "NotSigned" => "فایل امضا ندارد".into(),
            "HashMismatch" => "محتوای فایل بعد از امضا عوض شده".into(),
            "NotTrusted" => "گواهیِ امضاکننده موردِ اعتمادِ ویندوز نیست".into(),
            other => format!("امضا معتبر نیست ({other})"),
        });
    }
    let Some(subject) = line.strip_prefix("OK=") else {
        return Err("پاسخِ بررسیِ امضا خوانده نشد".into());
    };
    if let Some(want) = UPDATE_PUBLISHER {
        if !subject.contains(want) {
            return Err(format!("ناشرِ فایل انتظار نداشت: {subject}"));
        }
    }
    Ok(subject.to_string())
}

// دانلود installer جدید و اجرا (نصاب خودش اپ را می‌بندد و آپدیت می‌کند)
pub fn download_update(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", update_repo());
    let resp = ureq::get(&url)
        .set("User-Agent", "Shabgard")
        .timeout(Duration::from_secs(15))
        .call().map_err(|e| e.to_string())?;
    let j: Value = resp.into_json().map_err(|e| e.to_string())?;
    // asset اول که setup.exe است
    let mut dl_url = None;
    if let Some(assets) = j["assets"].as_array() {
        for a in assets {
            if let Some(name) = a["name"].as_str() {
                if name.contains("setup") && name.ends_with(".exe") {
                    dl_url = a["browser_download_url"].as_str().map(|s| s.to_string());
                    break;
                }
            }
        }
    }
    let Some(url) = dl_url else { return Err("فایل نصب در Releases پیدا نشد".into()) };
    let dest = std::env::temp_dir().join("shabgard-update-setup.exe");
    let _ = std::fs::remove_file(&dest);
    use tauri::Emitter;
    // نویزِ eventها را با throttle کاهش می‌دهیم (حداکثر هر 150ms یا با عوض‌شدنِ درصد)
    let last_pct = std::cell::Cell::new(-1i32);
    let last_emit = std::cell::Cell::new(
        std::time::Instant::now() - std::time::Duration::from_secs(1));
    let progress_cb = |downloaded: u64, total: Option<u64>| {
        let percent = total.map(|t| {
            if t == 0 { 0.0 } else { (downloaded.min(t) as f64 / t as f64) * 100.0 }
        });
        let pct_i = percent.map(|p| p as i32).unwrap_or(-1);
        let now = std::time::Instant::now();
        if pct_i == last_pct.get()
            && now.duration_since(last_emit.get()) < std::time::Duration::from_millis(150)
        {
            return;
        }
        last_pct.set(pct_i);
        last_emit.set(now);
        let _ = app.emit("update_progress", serde_json::json!({
            "stage": "download",
            "downloaded": downloaded,
            "total": total,
            "percent": percent.map(|p| (p * 10.0).round() / 10.0),
        }));
    };
    let n = download_file(&url, &dest, 20_000_000, Some(&progress_cb))
        .map_err(|e| format!("دانلودِ نسخهٔ جدید نشد: {e}"))?;
    // فایلِ نصبِ ویندوزی باید با MZ شروع شود — دانلودِ ناقص/صفحهٔ خطا نباید اجرا شود
    let is_pe = std::fs::File::open(&dest).ok().and_then(|mut f| {
        let mut b = [0u8; 2];
        std::io::Read::read_exact(&mut f, &mut b).ok().map(|_| &b == b"MZ")
    }).unwrap_or(false);
    if !is_pe {
        let _ = std::fs::remove_file(&dest);
        return Err("فایلِ دانلودشده معتبر نیست (ناقص یا مسدود)".into());
    }
    // چکِ MZ فقط «فایلِ PE است» را می‌گوید، نه «همان نصابِ ما است»؛ امضا این را می‌گوید.
    // فقط وقتی ناشر در زمانِ بیلد قفل شده باشد امضا را الزام می‌کنیم؛ وگرنه
    // نصاب‌های بدونِ امضا (که در اکثرِ ریلیزها هست) آپدیت را مسدود می‌کنند.
    if UPDATE_PUBLISHER.is_some() {
        match verify_update_signature(&dest) {
            Ok(signer) => log(format!("امضای نصب‌کنندهٔ آپدیت معتبر است: {signer}")),
            Err(e) => {
                let _ = std::fs::remove_file(&dest);
                return Err(format!("آپدیت متوقف شد — {e}"));
            }
        }
    } else {
        log("ناشرِ آپدیت قفل نشده — بررسیِ امضا رد شد");
    }
    log(format!("نسخهٔ جدید دانلود شد ({:.1}MB)", n as f64 / 1e6));
    Ok(dest)
}

// آینه‌های یک URLِ raw.githubusercontent برای دسترسی روی نت‌های فیلتر (مثل مخابرات).
// ورودی: https://raw.githubusercontent.com/{owner}/{repo}/{branch}/{path}
fn gen_mirrors(url: &str) -> Vec<String> {
    let prefix = "https://raw.githubusercontent.com/";
    if !url.starts_with(prefix) { return vec![]; }
    let rest = &url[prefix.len()..];
    let parts: Vec<&str> = rest.splitn(4, '/').collect();
    if parts.len() < 4 { return vec![]; }
    let (owner, repo, branch, path) = (parts[0], parts[1], parts[2], parts[3]);
    vec![
        format!("https://cdn.jsdelivr.net/gh/{owner}/{repo}@{branch}/{path}"),
        format!("https://fastly.jsdelivr.net/gh/{owner}/{repo}@{branch}/{path}"),
        format!("https://cdn.statically.io/gh/{owner}/{repo}/{branch}/{path}"),
        format!("https://ghproxy.net/{url}"),
        format!("https://raw.gitmirror.com/{owner}/{repo}/{branch}/{path}"),
    ]
}

pub fn list_from_subs_mode(subs: &[String], manual: &[String], game: bool) -> Vec<Server> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let push = |l: &str, out: &mut Vec<Server>, seen: &mut std::collections::HashSet<String>| {
        let l = l.trim();
        // کلیدِ یکتا = خودِ کانفیگ بدونِ بخشِ «#نام». تجمیع‌گرها یک سرور را با
        // ده‌ها اسمِ مختلف تکرار می‌کنند؛ قبلاً هر اسم یک ردیفِ جدا بود (۱۲.۹هزار
        // ردیف و رم/CPUِ اضافه) درحالی‌که همه یک کانفیگ‌اند.
        let key = l.split('#').next().unwrap_or(l);
        if l.contains("://") && !seen.contains(key) && (is_wireguard(l) || link_to_outbound(l).is_some() || singbox_outbound(l).is_some()) {
            seen.insert(key.to_string());
            let name = remark_of(l);
            out.push(Server { link: l.to_string(), cc: cc_of_name(&name), name, ping: None, icon: String::new() });
        }
    };
    for l in manual { push(l, &mut out, &mut seen); }
    // در حالتِ گیم، سابِ گیم اول می‌آید تا بهترین‌های بازی بالای لیست باشند
    let (cloud, game_sub) = (deobf(CLOUD_SUB_B64), deobf(GAME_SUB_B64));
    // آینه‌های سابِ ابری — روی خیلی از نت‌ها (مثل مخابرات) raw.githubusercontent
    // فیلتر/کند است؛ آینه‌ها احتمالِ دسترسی را چند برابر می‌کنند تا دست‌کم یکی
    // از کانفیگ‌هایِ کیوریت‌شدهٔ خودمان برسد.
    let cloud_mirrors = gen_mirrors(&cloud);
    let game_mirrors = gen_mirrors(&game_sub);
    let mut all: Vec<String> = if game {
        let mut v = vec![game_sub];
        v.extend(game_mirrors);
        v.push(cloud);
        v.extend(cloud_mirrors.clone());
        v
    } else {
        let mut v = vec![cloud];
        v.extend(cloud_mirrors);
        v
    };
    // منابعِ عمومی — تنوعِ سرور؛ هر کدام که در دسترس بود اضافه می‌شود
    all.extend(PUBLIC_SUBS.iter().map(|s| s.to_string()));
    all.extend(subs.iter().cloned());
    // گرفتنِ «موازی» همهٔ ساب‌ها — سریالی بودن یعنی اگر سابِ اول کند باشد بقیه هم عقب می‌افتند
    let results: Vec<(String, Option<String>)> = std::thread::scope(|s| {
        let hs: Vec<_> = all.iter().map(|u| s.spawn(move || (u.clone(), fetch_text(u)))).collect();
        hs.into_iter().map(|h| h.join().unwrap_or((String::new(), None))).collect()
    });
    for (_, txt) in results {
        if let Some(txt) = txt {
            let dec = if txt.contains("://") { txt } else { b64_str(&txt) };
            for l in dec.lines() { push(l, &mut out, &mut seen); }
        }
    }
    // فالبکِ تعبیه‌شده — حتی اگر هیچ سابی در دسترس نبود، دست‌کم کانفیگ‌های
    // آخرینِ build موجود باشند (بدون تکرار، به‌خاطرِ seen).
    let dec = if FALLBACK_SUB.contains("://") { FALLBACK_SUB.to_string() } else { b64_str(FALLBACK_SUB) };
    for l in dec.lines() { push(l, &mut out, &mut seen); }
    out
}

// دو پورتِ آزادِ *متفاوت* (هر دو listener هم‌زمان باز می‌شوند تا تلاقی نشود) — باگِ قبلی این بود.
fn free_ports() -> (u16, u16) {
    let l1 = std::net::TcpListener::bind("127.0.0.1:0").expect("bind1");
    let l2 = std::net::TcpListener::bind("127.0.0.1:0").expect("bind2");
    let p1 = l1.local_addr().unwrap().port();
    let p2 = l2.local_addr().unwrap().port();
    drop(l1); drop(l2);
    (p1, p2)
}
fn port_up(port: u16, ms: u64) -> bool {
    let dl = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < dl {
        if TcpStream::connect_timeout(&format!("127.0.0.1:{port}").parse().unwrap(), Duration::from_millis(200)).is_ok() { return true; }
        // ۳۰ms به‌جای ۱۲۰ms: اتصالِ محلی یا فوراً رد می‌شود یا آماده است؛ با ۱۲۰ms
        // به‌طورِ میانگین ~۶۰ms از «زمانِ وصل شدن» فقط در خوابِ همین حلقه می‌رفت.
        std::thread::sleep(Duration::from_millis(30));
    }
    false
}

// تأییدِ واقعیِ اتصال از طریقِ پراکسیِ محلی (نه فقط «پورت باز است»).
// یک درخواستِ واقعی می‌زند؛ اگر جواب نداد یعنی سرور/کانفیگ مرده و نباید «متصل» بگوییم.
// پروبِ سریعِ پیش از ست‌کردنِ پراکسیِ سیستم: اگر تونل واقعاً ترافیک رد نمی‌کند،
// اصلاً پراکسیِ ویندوز را عوض نکن تا «متصل شد» ولی اینترنتِ قطع‌شده نبینیم.
fn probe_proxy_quick(port: u16) -> bool {
    for url in [
        "https://www.gstatic.com/generate_204",
        "http://cp.cloudflare.com/generate_204",
    ] {
        let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { continue };
        let agent = ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(5)).build();
        if let Ok(r) = agent.get(url).call() {
            if r.status() == 204 || r.status() == 200 { return true; }
        }
    }
    false
}

fn probe_proxy(port: u16) -> bool {
    // اول https (چون سایت‌های واقعی https هستند و بعضی سرورها پورت ۸۰ را می‌بندند —
    // همین باعث می‌شد سرورِ سالم «جواب نداد» تشخیص داده شود)، بعد http به‌عنوانِ پشتیبان.
    for url in [
        "https://www.gstatic.com/generate_204",
        "https://cp.cloudflare.com/generate_204",
        "http://www.gstatic.com/generate_204",
    ] {
        let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { return false };
        let agent = ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(6)).build();
        if let Ok(r) = agent.get(url).call() {
            if r.status() == 204 || r.status() == 200 { return true; }
        }
    }
    false
}

// تأییدِ اتصال در پس‌زمینه (تا وصل‌شدن معطلِ تستِ شبکه نشود).
// اگر سرور واقعاً مرده باشد، با پیامِ روشن قطع می‌شود؛ پراکسیِ علی دست‌نخورده می‌ماند.
fn verify_async(port: u16, my_gen: u64) {
    std::thread::spawn(move || {
        // چند تلاش با فاصله: روی نت‌های DPIدار یک لحظهٔ بد (یا یک پروبِ ردشده) نباید
        // تونلِ سالم را قطع کند — قبلاً دو تلاشِ پشتِ‌سرهم (که با خطای سریع در ~۱ ثانیه
        // تمام می‌شد) باعث «وصل می‌شود، یک ثانیه اینترنت می‌آید، بعد قطع» می‌شد.
        let mut ok = false;
        for attempt in 0..3u32 {
            if probe_proxy(port) { ok = true; break; }
            if attempt < 2 {
                let alive = { let g = eng().lock().unwrap(); g.connected && g.port == port };
                if !alive { return; }
                std::thread::sleep(Duration::from_secs(2));
            }
        }
        if ok {
            if cur_gen() == my_gen { exits_iran(port); }
            return;
        }
        let (alive, frag, link) = {
            let g = eng().lock().unwrap();
            (g.connected && g.port == port, g.frag_active, g.link.clone())
        };
        if alive && cur_gen() == my_gen {
            // سیستم‌تست حذف شد: probe ناموفق اتصال را قطع نمی‌کند.
            // فقط اگر Fragment فعال بود، یک‌بار بدونِ Fragment امتحان می‌کنیم.
            if frag {
                if let Some(l) = link {
                    let (_, bypass, mux, apps) = last_opts().lock().unwrap().clone();
                    log("⚠️ با Fragment جواب نداد — بدونِ Fragment دوباره تلاش می‌کنم");
                    let _ = connect_via(&l, false, bypass, None, mux, apps);
                }
            }
            log("⚠️ probe اولیه ناموفق بود ولی هسته زنده است — اتصال حفظ شد");
        }
    });
}
// ==========================================================================
//   نگهبانِ خروجی — «وصل شدم ولی از ایران بیرون نرفتم» را شکست حساب کن
//   WARP کاربر را به نزدیک‌ترین لبه‌ی کلادفلر می‌برد و لبه‌ی نزدیکِ ایران هم
//   داخلِ ایران است؛ آن‌وقت اپ می‌گوید «متصل» ولی هیچ فیلترشکنی‌ای رخ نداده.
//   این بدتر از وصل‌نشدن است، چون کاربر خیال می‌کند محافظت دارد.
// ==========================================================================
fn exit_cc_via(port: u16) -> String {
    let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { return String::new() };
    let agent = ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(8)).build();
    for url in ["https://api.ip.sb/geoip", "http://ip-api.com/json/?fields=countryCode"] {
        let Ok(r) = agent.get(url).set("User-Agent", "Mozilla/5.0").call() else { continue };
        let Ok(txt) = r.into_string() else { continue };
        let Ok(j) = serde_json::from_str::<Value>(&txt) else { continue };
        let cc = j["country_code"].as_str().or_else(|| j["countryCode"].as_str()).unwrap_or("");
        if cc.len() == 2 { return cc.to_uppercase(); }
    }
    String::new()
}

// اگر خروجی داخلِ ایران باشد، این اتصال بی‌فایده است
fn exits_iran(port: u16) -> bool {
    let cc = exit_cc_via(port);
    if cc == "IR" { log("⚠️ خروجی داخلِ ایران است — این اتصال فیلترشکنی نمی‌کند"); return true; }
    if !cc.is_empty() { log(format!("خروجی: {cc}")); }
    false
}

// تأییدِ اتصالِ TUN (مستقیم — چون کلِ سیستم از تونل می‌رود)
fn probe_direct() -> bool {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(8)).build();
    for url in ["http://www.gstatic.com/generate_204", "http://cp.cloudflare.com/generate_204"] {
        if let Ok(r) = agent.get(url).call() {
            if r.status() == 204 || r.status() == 200 { return true; }
        }
    }
    false
}

// زمانِ اتصالِ TCP به سرور (ms) — برای رد کردنِ مرده‌ها و مرتب‌سازیِ کاندیدها
pub fn ping_tcp_ms(link: &str) -> Option<i32> {
    let (host, port) = host_port_of(link)?;
    let addr = format!("{host}:{port}");
    // اگر host دامنه باشد، to_socket_addrs آن را resolve می‌کند
    let mut addrs = std::net::ToSocketAddrs::to_socket_addrs(&addr).ok()?;
    let sa = addrs.next()?;
    let t0 = Instant::now();
    TcpStream::connect_timeout(&sa, Duration::from_millis(1800)).ok()?;
    Some((t0.elapsed().as_millis() as i32).max(1))
}

// بهترین لینکِ شناخته‌شده برای «وصل‌شدن از سینی»:
// از فایلِ نتایجِ تست (که test_batch بعد از هر تست کامل ذخیره می‌کند) کمترین
// پینگِ زندهٔ اخیر را برمی‌گرداند. None یعنی هنوز تستی انجام نشده.
pub fn best_cached_link() -> Option<String> {
    let txt = std::fs::read_to_string(app_data_dir().join("last_results.json")).ok()?;
    let v: Value = serde_json::from_str(&txt).ok()?;
    let rows: Vec<(i64, i64, String)> = v["results"].as_array()?
        .iter()
        .filter_map(|r| {
            let link = r["link"].as_str()?.to_string();
            let ping = r["ping"].as_i64()?;
            if ping < 0 { return None; }
            Some((ping, r["kbps"].as_i64().unwrap_or(0), link))
        })
        .collect();
    // اول کم‌پینگ‌ترین‌های «سرعت‌دار»؛ سرورِ پینگِ خوبِ بی‌سرعت فقط آخرین گزینه است
    let slow = |k: i64| if k > 0 && k < SPEED_MIN_KBPS as i64 { 1 } else { 0 };
    let best = rows.iter().min_by_key(|(p, k, _)| (slow(*k), *p))?;
    Some(best.2.clone())
}

// ── Failover: سوئیچِ خودکار به سرورِ بعدی ─────────────────────────────────
// وقتی سرور وسطِ جلسه فیلتر/کشته می‌شود، «قطع شد — دوباره وصل شو» تجربهٔ بدی است.
// اینجا از همان کشِ نتایجِ تست بهترین سرورِ *دیگر* انتخاب و بی‌صدا وصل می‌شود.
// ضدِ حلقه: حداکثر یک سوئیچ در ۹۰ ثانیه، فقط از نتایجِ کمتر از ۶ ساعت.
fn last_opts() -> &'static Mutex<(bool, bool, bool, Vec<String>)> {
    static O: OnceLock<Mutex<(bool, bool, bool, Vec<String>)>> = OnceLock::new();
    O.get_or_init(|| Mutex::new((false, false, false, Vec::new())))
}
fn failover_info() -> &'static Mutex<Option<(String, i64)>> {
    static F: OnceLock<Mutex<Option<(String, i64)>>> = OnceLock::new();
    F.get_or_init(|| Mutex::new(None))
}
fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64).unwrap_or(0)
}

// رابط این را در pollTick می‌خواند و یک‌بار پیامِ «به سرورِ بعدی سوئیچ شد» می‌دهد
pub fn take_failover() -> Option<(String, i64)> {
    failover_info().lock().unwrap().take()
}

// امتیازِ یک سرور برای انتخاب: کم = بهتر
fn result_score(ping: i64, kbps: i64, jitter: i64) -> i64 {
    // kbps == 0 یعنی «سرعت اندازه‌گیری نشده» (تستِ سبکِ پس‌زمینه) — جریمه ندارد
    let slow = if kbps == 0 || kbps >= SPEED_MIN_KBPS as i64 { 0 } else { 350 };
    ping + jitter * 2 + slow
}

fn best_other_link(prev: &str) -> Option<String> {
    let txt = std::fs::read_to_string(app_data_dir().join("last_results.json")).ok()?;
    let v: Value = serde_json::from_str(&txt).ok()?;
    let now = now_ms();
    v["results"].as_array()?
        .iter()
        .filter_map(|r| {
            let link = r["link"].as_str()?.to_string();
            if link == prev { return None; }
            let ping = r["ping"].as_i64()?;
            if ping < 0 { return None; }
            let t = r["t"].as_i64().unwrap_or(0);
            if now - t > 12 * 3600 * 1000 { return None; }
            let kbps = r["kbps"].as_i64().unwrap_or(0);
            let jitter = r["jitter"].as_i64().unwrap_or(0);
            Some((result_score(ping, kbps, jitter), link))
        })
        .min_by_key(|(s, _)| *s)
        .map(|(_, l)| l)
}

// از داخلِ خودِ watchdog صدا زده می‌شود؛ با موفقیت، نسل عوض می‌شود و watchdogِ
// قدیمی باید بلافاصله return کند.
fn failover_to_next(from: &str, why: &str) -> bool {
    use std::sync::atomic::{AtomicI64, Ordering};
    static LAST: AtomicI64 = AtomicI64::new(0);
    let now = now_ms();
    if now - LAST.load(Ordering::SeqCst) < 90_000 { return false; }
    let Some(next) = best_other_link(from) else { return false; };
    LAST.store(now, Ordering::SeqCst);
    log(format!("{why} — سوئیچِ خودکار به: {}", remark_of(&next)));
    let (frag, bypass, mux, apps) = { last_opts().lock().unwrap().clone() };
    match connect_via(&next, frag, bypass, None, mux, apps) {
        Ok(()) => {
            *failover_info().lock().unwrap() = Some((remark_of(&next), now));
            log("🔁 failover انجام شد — تونل روی سرورِ جدید بالا آمد");
            true
        }
        Err(e) => { log(format!("سوئیچِ خودکار نشد: {e}")); false }
    }
}

// ── موتورِ سریعِ تست: یک پروسهٔ هسته، N اینباند ──────────────────────────────
// ترفندِ v2rayN: به‌جای spawn کردنِ یک xray کامل برای هر کانفیگ (راه‌اندازیِ ~۱
// ثانیه + رمِ هر پروسه)، همهٔ کانفیگ‌های TCP-محور در *یک* پروسهٔ xray بالا
// می‌آیند؛ هر کانفیگ اینباندِ mixed خودش روی پورتِ جدا. sing-box-onlyها (hy2/tuic/wg)
// هم در یک پروسهٔ sing-box مشترک. نتیجه: شروعِ فاز۲ از ~۹۰×۱s به ~۱s می‌رسد.
fn build_multi_inbound_config(entries: &[(String, u16)]) -> Option<Value> {
    // ⚠️ outboundِ «block» باید وجود داشته باشد؛ قاعدهٔ QUIC به آن اشاره می‌کند
    let mut outs = vec![
        json!({ "tag": "direct", "protocol": "freedom" }),
        json!({ "tag": "block", "protocol": "blackhole" }),
    ];
    let mut rules = vec![
        json!({ "type": "field", "network": "udp", "port": "443", "outboundTag": "block" }),
    ];
    let mut seen_tags = std::collections::HashSet::new();
    let mut inbounds = Vec::new();
    for (idx, (link, port)) in entries.iter().enumerate() {
        let Some(mut ob) = link_to_outbound(link) else { continue };
        ob["mux"] = json!({ "enabled": false, "concurrency": -1 });
        let tag = format!("t{idx}");
        if !seen_tags.insert(tag.clone()) { continue; }
        ob["tag"] = json!(tag.clone());
        outs.insert(outs.len().saturating_sub(2), ob);   // قبل از direct/block بماند
        inbounds.push(json!({
            "tag": tag, "listen": "127.0.0.1", "port": port, "protocol": "mixed",
            "settings": { "auth": "noauth", "udp": false },
            "sniffing": { "enabled": false }
        }));
        rules.push(json!({ "type": "field", "inboundTag": [tag], "outboundTag": format!("t{idx}") }));
    }
    if inbounds.is_empty() { return None; }
    Some(json!({
        "log": { "loglevel": "error" },
        // DoH اول (روی نتِ مسموم مثلِ همراه‌اول DNSِ محلی جوابِ جعلی می‌دهد)، بعد resolverِ سیستم
        "dns": { "servers": ["https+local://1.1.1.1/dns-query", "localhost"], "queryStrategy": "UseIPv4" },
        "inbounds": inbounds,
        "outbounds": outs,
        "routing": { "domainStrategy": "AsIs", "rules": rules }
    }))
}

fn wg_endpoint_of(link: &str) -> Option<Value> {
    let conf = String::from_utf8(b64_safe(link.trim().trim_start_matches("wg://").trim_start_matches("WG://"))?).ok()?;
    parse_wg_conf(&conf)
}

fn build_multi_singbox_config(entries: &[(String, u16)]) -> Option<Value> {
    let mut outbounds = vec![json!({ "type": "direct", "tag": "direct" })];
    let mut endpoints: Vec<Value> = Vec::new();
    let mut rules = vec![
        json!({ "protocol": "dns", "action": "hijack-dns" }),
    ];
    let mut inbounds = Vec::new();
    for (idx, (link, port)) in entries.iter().enumerate() {
        let tag = format!("t{idx}");
        if is_wireguard(link) {
            // در sing-box ۱.۱۳ وایرگارد «endpoint» است نه outbound (قبلاً wg:// اینجا حذف می‌شد)
            let Some(mut ep) = wg_endpoint_of(link) else { continue };
            ep["tag"] = json!(tag.clone());
            endpoints.push(ep);
        } else {
            let Some(mut ob) = singbox_outbound(link) else { continue };
            ob["tag"] = json!(tag.clone());
            outbounds.insert(outbounds.len() - 1, ob);
        }
        inbounds.push(json!({ "type": "mixed", "tag": format!("in{idx}"), "listen": "127.0.0.1", "listen_port": port }));
        rules.push(json!({ "inbound": [format!("in{idx}")], "outbound": tag }));
    }
    if inbounds.is_empty() { return None; }
    Some(json!({
        "log": { "level": "error" },
        "dns": { "servers": [
            { "tag": "bootstrap-dns", "type": "https", "server": "1.1.1.1",
              "server_port": 443, "path": "/dns-query",
              "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "direct" },
            { "tag": "l", "type": "local" }
        ], "final": "l" },
        "inbounds": inbounds,
        "endpoints": endpoints,
        "outbounds": outbounds,
        "route": { "final": "direct", "default_domain_resolver": { "server": "bootstrap-dns" }, "rules": rules }
    }))
}

// ── «تأخیرِ واقعی» (real delay) — همان معیارِ v2rayN، بدونِ تخمینِ خوش‌بینانه ──
// باگِ قبلی: روی یک تونلِ CONNECTِ باز چند درخواستِ keep-alive می‌زدیم و نمونهٔ
// اول را دور می‌ریختیم. یعنی هزینهٔ «اتصالِ تازه به سرور» (TCP + TLS/REALITY +
// dialِ مقصد از سمتِ سرور) در عدد نمی‌آمد و پینگ از واقعیت کمتر می‌شد: سرور ۶۰ms
// نشان می‌داد ولی هر صفحه کند باز می‌شد، چون هر اتصالِ تازه همان هزینه را داشت.
// اینجا مثلِ v2rayN: برای هر نمونه agentِ تازه (اتصالِ تازه، بدونِ keep-alive) و
// مقصدِ پینگ: یک ۲۰۴ِ سادهٔ HTTP از داخلِ تونل — عمداً بدونِ TLS.
// عدد باید «RTTِ تونل» باشد، نه جمعِ دستِ‌دهیِ TCP+TLS؛ وگرنه در برابرِ v2rayN
// (که اتصال را باز نگه می‌دارد) بی‌دلیل کندتر دیده می‌شود.
const REAL_DELAY_URLS: [&str; 2] = [
    "http://cp.cloudflare.com/generate_204",
    "https://www.gstatic.com/generate_204",
];

fn probe_ok(r: &ureq::Response) -> bool { r.status() == 204 || r.status() == 200 }

// یک پاس برای هر کانفیگ: n درخواستِ ۲۰۴ پشتِ‌سرهم روی *همان* agent (اتصالِ گرم،
// بدونِ دستِ‌دهیِ مجدد). قبلاً این تابع خودش «بهترینِ ۲ نمونه» را برمی‌گرداند و
// worker سه‌بار صدایش می‌زد → تا ۶ درخواست برای یک کانفیگ، و جیتر هم از اختلافِ
// همان بهترین‌ها ساخته می‌شد (نویزِ اندازه‌گیری، نه ناپایداریِ واقعی).
fn delay_samples_via_proxy(port: u16, n: usize) -> Vec<i32> {
    if !port_up(port, 1200) { return Vec::new(); }
    for url in REAL_DELAY_URLS {
        let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { return Vec::new() };
        let agent = ureq::AgentBuilder::new()
            .proxy(px)
            .timeout(Duration::from_secs(6))
            .build();
        let mut samples = Vec::with_capacity(n.max(1));
        for _ in 0..n.max(1) {
            let t0 = Instant::now();
            match agent.get(url).call() {
                Ok(r) if probe_ok(&r) => {
                    let ms = (t0.elapsed().as_millis() as i32).max(1);
                    samples.push(ms);
                    // سرورِ کند: نمونهٔ بیشتر فقط تست را طول می‌دهد
                    if ms > JITTER_SAMPLE_MAX_MS { break; }
                }
                // این مقصد از این مسیر جواب نداد (فیلترِ پورت/میزبان) → مقصدِ بعدی
                _ => break,
            }
        }
        if !samples.is_empty() { return samples; }
    }
    Vec::new()
}

// (پینگ، جیتر) از نمونه‌های یک پاس. نمونهٔ اول دستِ‌دهیِ اتصال را هم در خود دارد،
// پس در جیتر شمرده نمی‌شود؛ پینگ میانه است تا یک نمونهٔ کند عدد را خراب نکند.
fn ping_jitter(samples: &[i32]) -> (i32, i32) {
    if samples.is_empty() { return (-1, 0); }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let ping = sorted[(sorted.len() - 1) / 2];
    let warm = if samples.len() > 1 { &samples[1..] } else { samples };
    let lo = warm.iter().min().copied().unwrap_or(ping);
    let hi = warm.iter().max().copied().unwrap_or(ping);
    (ping, (hi - lo).max(0))
}

// ── تستِ دانلودِ واقعی (KB/s) ───────────────────────────────────────────────
// پینگ فقط یک درخواستِ ۲۰۴ است: سرورِ شلوغ/سقف‌دار همان را سریع جواب می‌دهد ولی
// داده‌ی واقعی نمی‌دهد («پینگ خوب، سرعتِ صفر»). اینجا از داخلِ همان تونل یک دانلودِ
// کوتاه می‌زنیم: None یعنی هیچ بایتی نگذشت (سرورِ زندهٔ بی‌مصرف)، Some(kbps) یعنی
// واقعاً داده می‌دهد. سقفِ زمان/حجم دارد تا تست کند نشود.
// ⚠️ اندازه‌ی نمونه مهم است: با ۲۵۶KB، دانلود روی سرورهای سریع قبل از تمام‌شدنِ
// فازِ شروعِ آهسته (slow-start) تمام می‌شد و عدد ۵ تا ۱۰ برابر کمتر از واقعیت
// درمی‌آمد. اندازه‌گیریِ واقعی روی همین ماشین (کلادفلر، همان کانفیگ‌ها):
//   ۲۵۶KB → 638 و 822 KB/s ثبت شده بود؛ ۵۱۲KB → ۳۵۰۰–۸۴۰۰ KB/s؛ ۱۲ دانلودِ موازی
//   هم همان بازه را می‌داد (یعنی گلوگاه، هم‌زمانی نبود — خودِ نمونه کوچک بود).
// حالا ۵۱۲KB با سقفِ ۱٫۵s؛ اگر نمونه گیر کرد (مثلاً چند ثانیه برای اولین بایت)،
// یک نمونهٔ ۱ مگابایتی می‌گیریم و بهترین را برمی‌داریم.
// ⚠️ کفِ مخرج هم مهم است: با کفِ ۰٫۰۵s هر سروری بالای ۱۰ MB/s دوباره روی یک عددِ ثابت
// (۱۰۲۴۰) قفل می‌شد — همان مشکلی که با کفِ ۰٫۲s داشتیم، فقط بالاتر. حالا کف ۰٫۰۲s است
// و برای سرورهای خیلی سریع نمونهٔ ۲ مگابایتی گرفته می‌شود تا زمانِ اندازه‌گیری معنا داشته باشد.
fn speed_url(nbytes: usize) -> String {
    format!("https://speed.cloudflare.com/__down?bytes={nbytes}")
}
const SPEED_FALLBACK_URL: &str = "https://proof.ovh.net/files/10Mb.dat"; // اگر کلادفلر روی سرور فیلتر باشد
// مقصدِ جایگزینِ ارزان و پرسرعت: روی بعضی نت‌ها (همراه‌اول) خودِ کلادفلر/او‌وی‌اچ کند است
// و سرورِ سالم «بی‌سرعت» دیده می‌شود؛ jsDelivr روی همان نت‌ها سریع است.
const SPEED_ALT_URL: &str = "https://cdn.jsdelivr.net/npm/three@0.160.0/build/three.module.js";
const SPEED_MIN_KBPS: i32 = 20;       // کمتر از این = کند/نزدیکِ صفر (تهٔ لیست)
const SPEED_CAP_MS: u64 = 1200;
// ⚠️ مصرفِ اینترنت: هر نمونه از تونل دانلود می‌شود و روی سیم‌کارت حساب دارد. قبلاً
// ۵۱۲KB + نمونهٔ ۱MBِ تلاشِ دوم (که تقریباً هر سرورِ کندی می‌گرفت) ≈ ۱٫۵MB برای هر
// کانفیگ بود؛ «تستِ همه» با ۹۰ کانفیگ نزدیکِ ۱۳۵MB می‌خورد. حالا ۲۵۶KB با تلاشِ دومِ
// ۵۱۲KB (بدترین حالت ۷۶۸KB، نصفِ قبل) — رتبه‌بندی همان می‌ماند، مصرف نصف.
const SPEED_MAX_BYTES: usize = 262_144;
const SPEED_RETRY_KBPS: i32 = 300;    // زیرِ این یعنی نمونه احتمالاً «گیر» کرده، نه اینکه سرور کند باشد
const SPEED_RETRY_BYTES: usize = 524_288;
const SPEED_ESCALATE_KBPS: i32 = 4000; // از این سریع‌تر = نمونهٔ بزرگ‌تر، وگرنه دقتِ زمان‌سنجی عدد را می‌بَرد
const SPEED_ESCALATE_BYTES: usize = 1_048_576;
const SPEED_FLOOR_S: f64 = 0.02;      // کفِ مخرج؛ سقفِ نظری ۲۵ MB/s، بالاتر از آن عدد محافظه‌کارانه می‌شود
const SPEED_PARALLEL_BYTES: usize = 196_608; // هر استریم در سنجشِ دو-موازی (۱۹۲KB)

// ── بودجهٔ مصرفِ تست ────────────────────────────────────────────────────────
// هر بایتِ تست از تونل و از حجمِ کاربر کم می‌شود؛ «تستِ همه» نباید بی‌سقف باشد.
// با ۳۲MB سقف، ۴۰–۵۰ کانفیگ واقعاً سرعت‌سنجی می‌شوند و بقیه فقط پینگ می‌گیرند.
const TEST_BUDGET_MB: u64 = 32;
static TEST_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn test_bytes() -> u64 { TEST_BYTES.load(std::sync::atomic::Ordering::Relaxed) }
fn budget_left() -> u64 { (TEST_BUDGET_MB * 1_048_576).saturating_sub(test_bytes()) }

// یک نمونهٔ دانلود؛ فقط بدنه را زمان می‌گیرد (اتصال/TLS نباید در عدد بیاید).
// bool سوم = بدنه کامل آمد؛ بدنهٔ نصفه سرعتِ واقعی نیست.
fn speed_fetch(agent: &ureq::Agent, url: &str, want: usize) -> Option<(usize, f64, bool)> {
    // بودجه تمام شده → هیچ بایتی دانلود نکن
    if budget_left() < 16 * 1024 { return None }
    let want = want.min(budget_left() as usize);
    let resp = agent.get(url).call().ok()?;
    // ۲۰۶ هم مجاز است (سرورِ پشتیبان ممکن است Range بدهد)
    if !matches!(resp.status(), 200 | 204 | 206) { return None }
    let t_body = Instant::now();
    let mut rd = resp.into_reader();
    let mut buf = vec![0u8; 16_384];
    let mut total = 0usize;
    let deadline = Instant::now() + Duration::from_millis(SPEED_CAP_MS);
    loop {
        if total >= want || Instant::now() >= deadline { break }
        match rd.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(_) => break,
        }
    }
    TEST_BYTES.fetch_add(total as u64, std::sync::atomic::Ordering::Relaxed);
    if total == 0 { return None }            // این مسیر داده نداد → مسیرِ بعدی
    Some((total, t_body.elapsed().as_secs_f64().max(SPEED_FLOOR_S), total >= want))
}

fn kbps_of(bytes: usize, secs: f64) -> i32 { ((bytes as f64 / 1024.0 / secs) as i32).max(1) }

// بدنهٔ ناقص = سروری که استریم را نگه نمی‌دارد (فیلترِ پس از N کیلوبایت): تهٔ لیست،
// نه سرعتِ کامل. عددِ ۱ از SPEED_MIN_KBPS کمتر است و رتبه‌بندی می‌فرستدش آخر.
fn speed_score(bytes: usize, secs: f64, complete: bool) -> i32 {
    if !complete { return 1 }
    kbps_of(bytes, secs)
}

fn speed_measure(agent: &ureq::Agent, url: &str, want: usize) -> Option<i32> {
    let (bytes, secs, complete) = speed_fetch(agent, url, want)?;
    Some(speed_score(bytes, secs, complete))
}

// خوب‌کارکرد با دو استریمِ موازی: مرورگر و استریم هم چند اتصالِ هم‌زمان باز می‌کنند و
// تک‌استریم توانِ واقعی را کمتر نشان می‌دهد. فقط برای سرورهای سریع اجرا می‌شود تا
// برای سرورِ کند نه عدد عوض شود و نه دیتا هدر برود.
fn speed_two_streams(agent: &ureq::Agent, per_stream: usize) -> Option<i32> {
    if budget_left() < (per_stream as u64) * 2 + 16 * 1024 { return None }
    let t0 = Instant::now();
    let mut hs = Vec::new();
    for i in 0..2u32 {
        let a = agent.clone();
        let url = format!("{}&stream={i}", speed_url(per_stream));
        hs.push(std::thread::spawn(move || speed_fetch(&a, &url, per_stream)));
    }
    let parts: Vec<(usize, f64, bool)> = hs.into_iter().filter_map(|h| h.join().ok()).flatten().collect();
    // یک استریمِ نصفه عددِ جمعی را بی‌معنا می‌کند → عددِ تک‌استریمِ کامل معتبرتر است
    if parts.is_empty() || parts.iter().any(|p| !p.2) { return None }
    let total: usize = parts.iter().map(|p| p.0).sum();
    if total == 0 { return None }
    Some(kbps_of(total, t0.elapsed().as_secs_f64().max(SPEED_FLOOR_S)))
}

fn speed_via_proxy(port: u16) -> Option<i32> {
    let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { return None };
    let agent = ureq::AgentBuilder::new()
        .proxy(px)
        .timeout_connect(Duration::from_secs(3))
        .timeout_read(Duration::from_secs(3))
        .timeout(Duration::from_secs(8))
        .build();
    if let Some(k) = speed_measure(&agent, &speed_url(SPEED_MAX_BYTES), SPEED_MAX_BYTES) {
        // سرورِ خیلی سریع: ۵۱۲KB در چند ده میلی‌ثانیه تمام می‌شود و خطای زمان‌سنجی بزرگ
        // می‌شود؛ با نمونهٔ ۲ مگابایتی عدد پایدار می‌ماند.
        if k >= SPEED_ESCALATE_KBPS {
            let k2 = speed_measure(&agent, &speed_url(SPEED_ESCALATE_BYTES), SPEED_ESCALATE_BYTES);
            return Some(k2.map_or(k, |k2| k2.max(k)));
        }
        if k >= SPEED_RETRY_KBPS {
            // سرورِ خوب: با دو استریمِ موازی دقیق‌تر بسنج (اگر بودجه اجازه بدهد)
            if let Some(k2) = speed_two_streams(&agent, SPEED_PARALLEL_BYTES) { return Some(k2.max(k)) }
            return Some(k)
        }
        // نمونهٔ کوچک کند بود — با حجمِ بیشتر (که فازِ شروع را پشتِ سر می‌گذارد) دوباره بسنج
        if let Some(k2) = speed_measure(&agent, &speed_url(SPEED_RETRY_BYTES), SPEED_RETRY_BYTES) {
            return Some(k2.max(k));
        }
        // هنوز کند است: شاید خودِ مقصد روی این نت کند باشد؛ مقصدِ جایگزین را هم امتحان کن
        if k < SPEED_MIN_KBPS && budget_left() > 8 * 1_048_576 {
            if let Some(ka) = speed_measure(&agent, SPEED_ALT_URL, SPEED_MAX_BYTES) {
                if ka > k { return Some(ka); }
            }
        }
        return Some(k);
    }
    speed_measure(&agent, SPEED_ALT_URL, SPEED_MAX_BYTES)
        .or_else(|| speed_measure(&agent, SPEED_FALLBACK_URL, SPEED_RETRY_BYTES))
}

// تستِ دسته‌ای: اول TCP موازی (سریع، مرده‌ها کنار)، بعد تستِ واقعیِ فقط زنده‌ها (سقف‌دار).
// `on(index, ping)` بعد از هر کانفیگ صدا زده می‌شود تا رابط زنده به‌روز شود.
fn test_running() -> &'static std::sync::atomic::AtomicBool {
    static R: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    R.get_or_init(|| std::sync::atomic::AtomicBool::new(false))
}
// ── ابزارهای پروسهٔ مشترکِ تست ───────────────────────────────────────────────
#[derive(Clone, Copy, PartialEq)]
enum Core { Xray, SingBox }

// پروسه‌ها + کانفیگ‌های موقت؛ با Drop همیشه پاک می‌شوند (حتی اگر ترد panic کند)
struct ProcSet(Vec<(Child, PathBuf)>);
impl Drop for ProcSet {
    fn drop(&mut self) {
        for (c, f) in self.0.iter_mut() {
            let _ = c.kill();
            let _ = c.wait();
            let _ = std::fs::remove_file(f);
        }
    }
}

// پرچمِ «تست در جریان است» همیشه برمی‌گردد (قبلاً بعد از یک panic برای همیشه قفل می‌ماند
// و همهٔ تست‌های بعدی بی‌صدا -1 می‌شدند)
struct TestGuard;
impl Drop for TestGuard {
    fn drop(&mut self) { test_running().store(false, std::sync::atomic::Ordering::SeqCst); }
}

#[derive(Default)]
struct LaunchState { up: Vec<u16>, bad: usize }

fn port_open(port: u16) -> bool {
    TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(200)).is_ok()
}

fn core_can_run(core: Core, link: &str) -> bool {
    match core {
        Core::Xray => link_to_outbound(link).is_some(),
        Core::SingBox => if is_wireguard(link) { wg_endpoint_of(link).is_some() } else { singbox_outbound(link).is_some() },
    }
}

fn alloc_ports(k: usize) -> Vec<u16> {
    let mut listeners = Vec::with_capacity(k);
    let mut ports = Vec::with_capacity(k);
    for _ in 0..k {
        match std::net::TcpListener::bind("127.0.0.1:0") {
            Ok(l) => { ports.push(l.local_addr().map(|a| a.port()).unwrap_or(0)); listeners.push(l); }
            Err(_) => ports.push(0),
        }
    }
    drop(listeners);
    ports
}

static SHARED_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// یک پروسهٔ مشترک بالا می‌آورد. اگر هسته به‌خاطرِ «یک» کانفیگِ خراب نمیرد…
// …همه‌ی کانفیگ‌ها خراب می‌شدند (xray با یک outboundِ نامعتبر کلِ کانفیگ را رد می‌کند).
// راه‌حل: اگر هسته مُرد، لیست را نصف می‌کنیم و هر نیمه را جدا امتحان می‌کنیم تا
// فقط کانفیگ‌های خراب کنار بروند و بقیه تست شوند.
fn launch_shared(core: Core, entries: &[(String, u16)], my_gen: u64, procs: &mut ProcSet, st: &mut LaunchState) {
    if entries.is_empty() || cur_gen() != my_gen { return; }
    let entries: Vec<(String, u16)> = entries.iter().filter(|(l, _)| core_can_run(core, l)).cloned().collect();
    if entries.is_empty() { return; }
    let cfg = match core {
        Core::Xray => build_multi_inbound_config(&entries),
        Core::SingBox => build_multi_singbox_config(&entries),
    };
    let Some(cfg) = cfg else { return };
    let name = if core == Core::Xray { "xray.exe" } else { "sing-box.exe" };
    let tmp = std::env::temp_dir().join(format!("sbmulti_{}_{}_{}.json",
        if core == Core::Xray { "xray" } else { "sb" }, std::process::id(),
        SHARED_SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    if std::fs::write(&tmp, serde_json::to_vec(&cfg).unwrap_or_default()).is_err() { return; }
    let mut cmd = Command::new(bin(name));
    cmd.arg("run").arg("-c").arg(&tmp);
    if core == Core::Xray { cmd.env("XRAY_LOCATION_ASSET", asset_dir()); }
    // خطاهای هستهٔ مشترک را نگه دار؛ وگرنه «همه صفر شدند» هیچ دلیلی در لاگ ندارد
    let mut c = match cmd.creation_flags(NOWIN)
        .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn()
    {
        Ok(c) => c,
        Err(e) => { log(format!("اجرای {name} نشد: {e}")); let _ = std::fs::remove_file(&tmp); return; }
    };
    attach_core_log(&mut c);
    adopt(c.id());
    // صبر تا همهٔ اینباندها بالا بیایند (یک بار، نه per-config) یا هسته بمیرد
    let dl = Instant::now() + Duration::from_secs(if core == Core::Xray { 6 } else { 8 });
    let mut died = false;
    loop {
        if cur_gen() != my_gen { break; }
        if let Ok(Some(_)) = c.try_wait() { died = true; break; }
        if entries.iter().all(|(_, p)| port_open(*p)) { break; }
        if Instant::now() >= dl { break; }
        std::thread::sleep(Duration::from_millis(100));
    }
    if cur_gen() != my_gen {
        let _ = c.kill(); let _ = c.wait(); let _ = std::fs::remove_file(&tmp);
        return;
    }
    if died {
        let _ = std::fs::remove_file(&tmp);
        if entries.len() > 1 {
            let (a, b) = entries.split_at(entries.len() / 2);
            launch_shared(core, a, my_gen, procs, st);
            launch_shared(core, b, my_gen, procs, st);
        } else {
            st.bad += 1;
            if st.bad <= 5 { log(format!("کانفیگِ ناسازگار با {name} کنار گذاشته شد: {}", remark_of(&entries[0].0))); }
        }
        return;
    }
    st.up.extend(entries.iter().map(|(_, p)| *p));
    procs.0.push((c, tmp));
}

const MAX_TCP_TEST: usize = 2000;   // سقفِ کانفیگ‌های TCP-محور در فاز۲ (به ترتیبِ کمترین RTT)
const MAX_UDP_TEST: usize = 2000;    // سقفِ hy2/tuic/wg/anytls
// هدف: تا وقتی ۱۰ کانفیگ با پینگ زیر ۴۰۰ نداریم، تست ادامه یابد (early-exit در worker loop)
const GOOD_PING_TARGET: i32 = 400;
const GOOD_COUNT_TARGET: usize = 25;
// جیتر: یک نمونه فقط «شانس» است؛ سروری که یک‌بار ۱۲۰ms و بارِ بعد ۶۰۰ms می‌دهد
// برای تماس/بازی بدتر از سرورِ پایدارِ ۲۰۰ms است. هر کانفیگ در یک پاس
// PING_SAMPLES نمونه می‌گیرد و میانه/اختلاف همان‌جا حساب می‌شود.
const PING_SAMPLES: usize = 3;
// کندتر از این = سرورِ آخرِ لیست؛ نمونهٔ بیشتری گرفته نمی‌شود.
const JITTER_SAMPLE_MAX_MS: i32 = 900;
// بعد از این تعداد نمونه، آستانهٔ «سرورِ خوب» از میانهٔ خودِ نت ساخته می‌شود
// (آستانهٔ ثابتِ ۴۰۰ روی نتِ کند هیچ‌وقت پر نمی‌شد و روی نتِ سریع سخت‌گیر نبود).
const ADAPT_SAMPLES: usize = 24;
const TEST_WORKERS: usize = 12;

// خروجی: (پینگ، سرعت KB/s) برای هر کانفیگ — پینگِ منفی یعنی مرده/بی‌مصرف
pub fn test_batch<F: Fn(usize, i32, i32) + Send + Sync + 'static>(links: &[String], ping_only: bool, on: F) -> Vec<(i32, i32, i32)> {
    use std::sync::atomic::Ordering;
    // ورودیِ دوم ممنوع — پروسهٔ مشترک و اسلاتِ sing-box فقط یک‌جا قابل مدیریت‌اند
    if test_running().swap(true, Ordering::SeqCst) {
        log("تست دیگری در جریان است");
        // -2 = تست‌نشده؛ «مرده» (-1) نیست و نباید در کش/آمار خراب ثبت شود
        return vec![(-2, 0, 0); links.len()];
    }
    let _guard = TestGuard;   // با خروج (حتی panic) پرچم را برمی‌گرداند
    test_batch_inner(links, ping_only, on)
}

fn test_batch_inner<F: Fn(usize, i32, i32) + Send + Sync + 'static>(links: &[String], ping_only: bool, on: F) -> Vec<(i32, i32, i32)> {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let n = links.len();
    if n == 0 { return vec![]; }
    log(format!("شروعِ تستِ {} سرور (TCP + هستهٔ مشترک + دانلودِ واقعی)…", n));
    TEST_BYTES.store(0, std::sync::atomic::Ordering::Relaxed);   // بودجهٔ این اجرا از صفر
    let links = Arc::new(links.to_vec());
    // (پینگ، سرعت KB/s، جیتر ms) — جیتر برای رتبه‌بندی و failover استفاده می‌شود
    let res = Arc::new(Mutex::new(vec![(-1i32, 0i32, 0i32); n]));

    // ── فاز ۱: TCP موازی (RTT را هم نگه می‌داریم تا بهترین‌ها اول تست شوند) ──
    let rtt = Arc::new(Mutex::new(vec![-1i32; n]));
    {
        let idx = Arc::new(AtomicUsize::new(0));
        let mut hs = vec![];
        for _ in 0..64.min(n) {
            let (rtt, idx, links) = (rtt.clone(), idx.clone(), links.clone());
            hs.push(std::thread::spawn(move || loop {
                let i = idx.fetch_add(1, Ordering::SeqCst);
                if i >= links.len() { break; }
                // hy2/tuic/wg روی UDP هستند؛ TCP prefilter ردشان می‌کند → زنده فرض کن (فاز۲ واقعی تست می‌کند)
                if is_singbox_only(&links[i]) { rtt.lock().unwrap()[i] = 150; }
                else if let Some(ms) = ping_tcp_ms(&links[i]) { rtt.lock().unwrap()[i] = ms; }
            }));
        }
        for h in hs { let _ = h.join(); }
    }
    let rtts = rtt.lock().unwrap().clone();
    let mut tcp_idx: Vec<usize> = (0..n).filter(|&i| rtts[i] >= 0 && !is_singbox_only(&links[i])).collect();
    let mut udp_idx: Vec<usize> = (0..n).filter(|&i| rtts[i] >= 0 && is_singbox_only(&links[i])).collect();
    // ⚠️ روی بعضی نت‌ها (و خیلی از سیم‌کارت‌ها) اتصالِ مستقیمِ TCP به IPِ سرورها بسته است.
    // آن‌وقت این پیش‌فیلتر *همه* را «مرده» می‌دید و کاربر بعد از «تست همه» هیچ سروری
    // پیدا نمی‌کرد، بدونِ اینکه حتی یک کانفیگ واقعاً تست شده باشد.
    // اگر تقریباً هیچ‌کدام از TCP-ها جواب نداد، پیش‌فیلتر را نادیده بگیر و همه را
    // به تستِ واقعی (هستهٔ مشترک) بفرست.
    let tcp_total = (0..n).filter(|&i| !is_singbox_only(&links[i])).count();
    if tcp_total >= 10 && tcp_idx.len() * 10 < tcp_total {
        let mut extra: Vec<usize> = (0..n)
            .filter(|&i| !tcp_idx.contains(&i) && !udp_idx.contains(&i) && !is_singbox_only(&links[i]))
            .collect();
        extra.sort_by_key(|&i| if rtts[i] >= 0 { 0 } else { 1 });
        log(format!("پیش‌فیلترِ TCP روی این نت معتبر نیست ({} از {} جواب داد) — همهٔ کانفیگ‌ها واقعاً تست می‌شوند",
            tcp_idx.len(), tcp_total));
        tcp_idx.extend(extra);
    }
    // کم‌پینگ‌ترین‌ها اول؛ بعد سقف (قبلاً به ترتیبِ فایل بریده می‌شد و بهترین‌ها می‌افتادند)
    tcp_idx.sort_by_key(|&i| rtts[i]);
    tcp_idx.truncate(MAX_TCP_TEST);
    udp_idx.truncate(MAX_UDP_TEST);
    log(format!("TCP زنده: {} · UDP/QUIC کاندید: {}", tcp_idx.len(), udp_idx.len()));
    // مرده‌ها و بریده‌شده‌ها را فوراً منتشر کن (‎-1‎)
    {
        let keep: std::collections::HashSet<usize> = tcp_idx.iter().chain(udp_idx.iter()).copied().collect();
        for i in 0..n { if !keep.contains(&i) { on(i, -1, 0); } }
    }

    let my_gen = cur_gen();

    // ── فاز ۲: دو پروسهٔ مشترک (xray برای TCP-محورها + sing-box برای hy2/tuic/wg) ──
    // هر کانفیگ اینباندِ اختصاصی روی پورتِ جدا دارد → تستِ موازی بدونِ ۹۰ پروسه.
    struct Job { gi: usize, port: u16 }
    let mut procs = ProcSet(vec![]);
    let mut jobs: Vec<Job> = vec![];
    // TCP با Xray و پروتکل‌های UDP/خاص با sing-box تست می‌شوند؛ پرچم insecure نادیده گرفته می‌شود.
    let mut xr_idx: Vec<usize> = vec![];
    let mut sb_idx: Vec<usize> = udp_idx.clone();
    for &i in tcp_idx.iter() {
        if needs_singbox(&links[i]) { sb_idx.push(i); } else { xr_idx.push(i); }
    }
    for core in [Core::Xray, Core::SingBox] {
        let (name, idxs): (&str, &Vec<usize>) = match core {
            Core::Xray => ("xray.exe", &xr_idx),
            Core::SingBox => ("sing-box.exe", &sb_idx),
        };
        if idxs.is_empty() { continue; }
        if !core_exists(name) { log_missing_core(name); continue; }
        let ports = alloc_ports(idxs.len());
        let mut ent: Vec<(String, u16)> = vec![];
        let mut gis: Vec<usize> = vec![];
        for (&gi, &p) in idxs.iter().zip(ports.iter()) {
            if p > 0 { ent.push((links[gi].clone(), p)); gis.push(gi); }
        }
        let mut st = LaunchState::default();
        launch_shared(core, &ent, my_gen, &mut procs, &mut st);
        log(format!("{name} مشترک: {} کانفیگ آماده، {} ناسازگار", st.up.len(), st.bad));
        for (gi, (_, p)) in gis.iter().zip(ent.iter()) {
            if st.up.contains(p) { jobs.push(Job { gi: *gi, port: *p }); }
        }
    }
    // کانفیگ‌هایی که هسته نپذیرفت → -1 (تا رابط منتظرِ نتیجه نماند)
    {
        let job_set: std::collections::HashSet<usize> = jobs.iter().map(|j| j.gi).collect();
        for &gi in tcp_idx.iter().chain(udp_idx.iter()) {
            if !job_set.contains(&gi) { on(gi, -1, 0); }
        }
    }
    // pop از انتها برمی‌دارد → کمترین RTT آخر بماند تا اول تست شود
    jobs.sort_by_key(|j| std::cmp::Reverse(rtts[j.gi]));

    let nworkers = TEST_WORKERS.min(jobs.len().max(1));
    let jobs = Arc::new(Mutex::new(jobs));
    let on = Arc::new(on);   // closure بینِ workerها share شود (Clone لازم نیست)
    // پینگِ خام (قبل از گیتِ سرعت) — برای چترِ ایمنیِ پایینِ همین تابع
    let rawv = Arc::new(Mutex::new(vec![-1i32; n]));
    // شمارندهٔ کانفیگ‌هایِ خوب (پینگ < ۴۰۰) — وقتی به ۱۰ رسید، تست متوقف می‌شود
    let good_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    // آستانهٔ «خوب» که با خودِ نت تنظیم می‌شود + نمونه‌های اولیه برای محاسبهٔ میانه
    let good_thr = Arc::new(std::sync::atomic::AtomicI32::new(GOOD_PING_TARGET));
    let seen = Arc::new(Mutex::new(Vec::<i32>::new()));
    let mut workers = vec![];
    for _ in 0..nworkers {
        let (jobs, res, on, rawv, good_count, stop, good_thr, seen) = (jobs.clone(), res.clone(), on.clone(), rawv.clone(), good_count.clone(), stop.clone(), good_thr.clone(), seen.clone());
        workers.push(std::thread::spawn(move || loop {
            if cur_gen() != my_gen { break; }
            if stop.load(std::sync::atomic::Ordering::SeqCst) { break; }
            let job = { let mut j = jobs.lock().unwrap(); j.pop() };
            let Some(job) = job else { break };
            // ── یک پاسِ اندازه‌گیری، سه نمونه ──
            // سه نمونه == سه درخواست (قبلاً هر «نمونه» خودش ۲ درخواست بود → ۶).
            // ping_only (تازه‌سازیِ پس‌زمینه هنگامِ اتصال) فقط یک نمونه می‌گیرد تا
            // پهنای‌باندِ تونلِ فعال خورده نشود.
            let n = if ping_only { 1 } else { PING_SAMPLES };
            let (ping, jitter) = ping_jitter(&delay_samples_via_proxy(job.port, n));
            rawv.lock().unwrap()[job.gi] = ping;
            // ── آستانهٔ تطبیقی ── بعد از ۲۴ نمونهٔ سالم، «خوب» از میانهٔ خودِ نت
            // ساخته می‌شود (بین ۳۰۰ و ۹۰۰ms) تا روی نتِ کند لیست خالی نشود و روی نتِ
            // سریع، سرورهای متوسط هم «خوب» حساب نشوند.
            if ping >= 0 {
                let mut s = seen.lock().unwrap();
                if s.len() < ADAPT_SAMPLES {
                    s.push(ping);
                    if s.len() == ADAPT_SAMPLES {
                        let mut c = s.clone(); c.sort_unstable();
                        let med = c[c.len() / 2];
                        let thr = (((med as f64) * 1.7).round() as i32).clamp(300, 900);
                        if thr != good_thr.load(std::sync::atomic::Ordering::SeqCst) {
                            good_thr.store(thr, std::sync::atomic::Ordering::SeqCst);
                            log(format!("آستانهٔ سرورِ خوب روی این نت: {thr}ms (میانهٔ {med}ms از {} نمونه)", c.len()));
                        }
                    }
                }
            }
            // پینگِ خوب کافی نیست: اگر دانلودِ واقعی هیچ بایتی نداد، سرور «زندهٔ بی‌مصرف»
            // است (شلوغ/سقفِ اتصال/فیلترِ باندپهن) → مرده حساب می‌شود. اگر داده داد ولی
            // کند بود، سرعتش هم می‌رود تا رابط تهٔ لیست ببردش.
            //
            // ping_only = تازه‌سازیِ پس‌زمینه هنگامِ اتصال: دانلود نمی‌زنیم تا
            // پهنای‌باندِ تونلِ فعال خورده نشود؛ پینگ معتبر است و سرعت نامعلوم (۰).
            let mut measured = false;
            let (ping, kbps) = if ping < 0 {
                (-1, 0)
            } else if ping_only || budget_left() < 256 * 1024 {
                (ping, 0)     // بودجه تمام شد → فقط پینگ (سرور «مرده» ثبت نمی‌شود)
            } else {
                measured = true;
                (ping, speed_via_proxy(job.port).unwrap_or(0))
            };
            let ping = if measured && kbps == 0 { -1 } else { ping };
            res.lock().unwrap()[job.gi] = (ping, kbps, jitter);
            on(job.gi, ping, kbps);
            // اگر کانفیگِ خوبی (پینگ < ۴۰۰) پیدا شد، شمارنده را بالا ببر؛
            // وقتی به ۱۰ رسید، بقیهٔ تست متوقف می‌شود («تا ۱۰ کانفیگِ خوب»).
            let thr = good_thr.load(std::sync::atomic::Ordering::SeqCst);
            // «خوب» یعنی پینگِ کم AND دادهٔ واقعی؛ روی همراه‌اول پینگِ ۲۰۴ جواب می‌دهد
            // ولی دانلود تقریباً صفر است — نباید تست را زودتر از موعد متوقف کند.
            let usable = ping_only || kbps >= SPEED_MIN_KBPS;
            if ping >= 0 && ping < thr && usable {
                let prev = good_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if prev + 1 >= GOOD_COUNT_TARGET {
                    stop.store(true, std::sync::atomic::Ordering::SeqCst);
                    log(format!("✅ {} کانفیگ با پینگ زیر {} پیدا شد — تست متوقف شد", prev + 1, thr));
                }
            }
        }));
    }
    for w in workers { let _ = w.join(); }
    // کانفیگ‌هایی که به‌خاطرِ رسیدن به ۱۰ کانفیگِ خوب تست نشدند → -1 (تا UI منتظر نماند)
    {
        let remaining: Vec<usize> = jobs.lock().unwrap().iter().map(|j| j.gi).collect();
        {
            // -2 = «تست نشد» (به‌خاطرِ سقفِ ۱۰ سرورِ خوب) — نه «خراب»
            let mut r = res.lock().unwrap();
            for &gi in &remaining { r[gi] = (-2, 0, 0); }
        }
        for gi in remaining { on(gi, -2, 0); }
    }
    drop(procs);   // هسته‌های مشترک + کانفیگ‌های موقت پاک شوند

    if cur_gen() != my_gen { log("تست کنسل شد"); }
    let out0 = res.lock().unwrap().clone();
    let mut out = out0;
    // ── چترِ ایمنی ── اگر هیچ سروری حتی یک بایت از مسیرِ دانلود نگرفت ولی پینگ‌هایش
    // سالم بود، مشکل خودِ مسیرِ دانلود روی این نت است (نه سرورها)؛ در این حالت
    // نباید کلِ لیست «مرده» شود → فقط پینگ معتبر می‌شود (سرعت ناشناخته = ۰).
    {
        let raw = rawv.lock().unwrap().clone();
        let raw_alive = raw.iter().filter(|&&p| p >= 0).count();
        let alive = out.iter().filter(|p| p.0 >= 0).count();
        if raw_alive > 0 && alive == 0 {
            log("تستِ دانلود روی این نت جواب نداد — فقط پینگ معتبر شد");
            for i in 0..n { if raw[i] >= 0 { out[i] = (raw[i], 0, 0); on(i, raw[i], 0); } }
        }
    }
    let working = out.iter().filter(|p| p.0 >= 0).count();
    let fast = out.iter().filter(|p| p.0 >= 0 && p.1 >= SPEED_MIN_KBPS).count();
    log(format!("تست تمام شد — {} سرورِ واقعاً کارآمد ({} با سرعتِ قابلِ‌قبول)", working, fast));
    log(format!("مصرفِ این تست: {:.1}MB از سقفِ {}MB{}",
        test_bytes() as f64 / 1_048_576.0, TEST_BUDGET_MB,
        if budget_left() < 256 * 1024 { " — بودجه تمام شد، بقیه فقط پینگ شدند" } else { "" }));
    if working == 0 {
        let why = core_err_tail(3);
        if !why.is_empty() { log(format!("علت از لاگِ هسته: {why}")); }
    }
    // ذخیرهٔ نتایج برای «وصل‌شدن از سینی» (best_cached_link)
    // نتایجِ قبلی را نگه دار: حالا تست دسته‌ای است و هر بار بخشی از لیست می‌آید؛
    // اگر فایل بازنویسی شود «بهترین سرور از سینی» فقط دستهٔ آخر را می‌بیند.
    // فقط زنده‌ها ذخیره می‌شوند تا فایل با هزاران کانفیگ باد نکند.
    let path = app_data_dir().join("last_results.json");
    // (پینگ، زمانِ تست) — قبلاً زمان ذخیره نمی‌شد و «اتصال به بهترین از سینی»
    // می‌توانست یک سرورِ ماه‌ها مرده را انتخاب کند. حالا هر نتیجه ۳ روز اعتبار دارد.
    const KEEP_MS: i64 = 3 * 24 * 3600 * 1000;
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64).unwrap_or(0);
    // (پینگ، سرعت، جیتر، زمانِ تست)
    let mut merged: std::collections::BTreeMap<String, (i64, i64, i64, i64)> = std::collections::BTreeMap::new();
    if let Ok(txt) = std::fs::read_to_string(&path) {
        if let Ok(old) = serde_json::from_str::<Value>(&txt) {
            if let Some(arr) = old["results"].as_array() {
                for r in arr {
                    if let (Some(l), Some(p)) = (r["link"].as_str(), r["ping"].as_i64()) {
                        if p < 0 { continue; }
                        let k = r["kbps"].as_i64().unwrap_or(0);
                        let j = r["jitter"].as_i64().unwrap_or(0);
                        // رکوردهای قدیمیِ بی‌زمان (نسخهٔ قبل) یک‌بار «الان» ثبت می‌شوند
                        let t = r["t"].as_i64().unwrap_or(now_ms);
                        if now_ms - t <= KEEP_MS { merged.insert(l.to_string(), (p, k, j, t)); }
                    }
                }
            }
        }
    }
    for (l, (ping, kbps, jitter)) in links.iter().zip(out.iter()) {
        if *ping >= 0 {
            if ping_only {
                // سرعت/جیتر در این دور اندازه‌گیری نشد → مقدارِ قبلی را نگه دار
                let prev = merged.get(l).map(|x| (x.1, x.2)).unwrap_or((0, 0));
                merged.insert(l.clone(), (*ping as i64, prev.0.max(*kbps as i64),
                                         prev.1.max(*jitter as i64), now_ms));
            } else {
                merged.insert(l.clone(), (*ping as i64, *kbps as i64, *jitter as i64, now_ms));
            }
        }
    }
    let results: Vec<Value> = merged.into_iter()
        .map(|(l, (p, k, j, t))| json!({ "link": l, "ping": p, "kbps": k, "jitter": j, "t": t })).collect();
    let _ = std::fs::write(&path,
        serde_json::to_vec(&json!({ "at": chrono_now(), "results": results })).unwrap_or_default());
    out
}

fn free_port() -> u16 { free_ports().0 }

fn asset_dir() -> PathBuf {
    bin("xray.exe").parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."))
}

// ---------- کانفیگِ xray (سبکِ v2rayN: تک‌پورتِ mixed + dns + بلاکِ QUIC) ----------
fn build_config(link: &str, port: u16, fragment: bool, bypass_iran: bool, metrics_port: u16, mux_on: bool, apps: &[String]) -> Option<Value> {
    let mut ob = link_to_outbound(link)?;
    // ── Mux (اختیاری؛ پیش‌فرض خاموش) ──
    // اندازه‌گیریِ واقعی روی همین سرورها (۸MB دانلود از speed.cloudflare.com، دوبار هر حالت):
    //   shadowsocks:  بدونِ Mux ۴٫۲۳ MB/s  |  با Mux ۴٫۱۴ MB/s
    //   vless+ws+tls: بدونِ Mux ۴٫۱۵ MB/s  |  با Mux ۴٫۱۲ MB/s
    // یعنی Mux برای دانلود چیزی اضافه نمی‌کند (طبقِ مستنداتِ Xray: «Mux برای کاهشِ
    // دست‌دهی است، نه افزایشِ توان؛ برای دانلود/استریم اثرِ منفی دارد»). پس پیش‌فرض
    // خاموش است و فقط اگر کاربر «باز شدنِ سریع‌ترِ صفحه‌های پر از درخواستِ ریز» را
    // بخواهد روشن می‌شود.
    // با flow=xtls-rprx-vision هم اصلاً مجاز نیست (آزمایش: با Mux اتصال کاملاً قطع شد).
    let vision = ob.pointer("/settings/vnext/0/users/0/flow")
        .and_then(|v| v.as_str()).map(|f| !f.is_empty()).unwrap_or(false);
    ob["mux"] = if mux_on && !vision {
        // xudp: UDP هم از همان تونل می‌رود (برای برنامه‌هایی که SOCKS را مستقیم صدا می‌زنند)
        json!({ "enabled": true, "concurrency": 8, "xudpConcurrency": 16, "xudpProxyUDP443": "reject" })
    } else {
        json!({ "enabled": false, "concurrency": -1 })
    };
    // بهینه‌سازیِ سوکتِ خروجی — همان چیزی که v2rayN تنظیم می‌کند:
    //   • tcpNoDelay: خاموش‌کردنِ Nagle (نوشتنِ کوچک بی‌دلیل معطل نمی‌شود → تأخیر کمتر)
    //   • tcpKeepAliveIdle: زنده‌نگه‌داشتنِ اتصال برای جلوگیری از سردشدنِ مسیر
    // ⚠️ tcpFastOpen و happyEyeballs عمداً حذف شدند. v2rayN هر دو را خاموش دارد و
    // روی همراه‌اول (DPI + میدل‌باکس) همین دو باعث می‌شدند اتصال‌ها «بی‌صدا گیر کنند»:
    // SYNِ همراهِ داده دور ریخته می‌شد و تلاشِ موازیِ IPv6 روی نتِ بدونِ IPv6 وقت می‌گرفت.
    // نتیجه‌اش همان چیزی بود که کاربر می‌دید: «وصل شدم ولی هیچ صفحه‌ای باز نمی‌شود».
    let sock = json!({
        "tcpNoDelay": true, "tcpKeepAliveIdle": 60, "domainStrategy": "UseIPv4"
    });
    ob["streamSettings"]["sockopt"] = sock;
    if fragment {
        // ── ضدِ DPI (نسخه‌ی درست) ──
        // روشِ قبلی: یک outboundِ freedom جدا با fragment/noises و dialerProxy.
        // در Xray 26 هر سه deprecated شده‌اند («noise» حتی خطا می‌دهد) و مهم‌تر: با
        // length=10-40 و interval=5-15، هر ClientHello به ~۲۰ بسته با ۵–۱۵ms فاصله
        // می‌شکست → ۲۰۰–۴۰۰ms تأخیر روی *هر* اتصال و عملاً کندتر از بدونِ Fragment.
        // حالا finalmask روی همان اتصالِ واقعیِ سرور اعمال می‌شود: تکه‌های کوچک، فاصله‌ی
        // ۱–۲ms (فقط برای اینکه کرنل بسته‌ها را دوباره به هم نچسباند) و سقفِ تعدادِ تکه.
        // برای کانفیگ‌های بدونِ TLS، «tlshello» هیچ‌وقت مطابقت ندارد → بایت‌های اولِ
        // استریم را می‌شکنیم.
        let sec = ob.pointer("/streamSettings/security").and_then(|v| v.as_str()).unwrap_or("none");
        let packets = if sec == "none" { "1-4" } else { "tlshello" };
        ob["streamSettings"]["finalmask"] = json!({
            "tcp": [{
                "type": "fragment",
                "settings": {
                    "packets": packets,
                    "lengths": ["1-3", "4-8", "10-30"],
                    "delays": ["1-2"],
                    "maxSplit": "6-10"
                }
            }]
        });
    }
    // برچسبِ خروجیِ اصلی — قاعده‌های per-app با همین tag تونل را هدف می‌گیرند
    if ob.get("tag").and_then(|t| t.as_str()).map(|t| t.is_empty()).unwrap_or(true) {
        ob["tag"] = json!("proxy");
    }
    let mut outs = vec![ob];
    outs.push(json!({ "tag": "direct", "protocol": "freedom" }));
    outs.push(json!({ "tag": "block", "protocol": "blackhole" }));
    // قوانینِ مسیریابی
    let mut rules = vec![
        // شبکه‌ی محلی/پرینتر/NAS همیشه مستقیم — در حالتِ پراکسی هم نباید از تونل رد شود
        json!({ "type": "field", "ip": ["geoip:private"], "outboundTag": "direct" }),
        // بلاکِ QUIC (UDP 443) تا مرورگر برود روی TCP — کلیدِ بازشدنِ یوتوب/گوگل
        json!({ "type": "field", "network": "udp", "port": "443", "outboundTag": "block" }),
    ];
    // ── per-app در حالتِ پراکسی ──
    // قاعده‌های «process» فقط در TUN/گیم واقعاً کار می‌کنند؛ آنجا sing-box خودش نامِ
    // برنامه را می‌بیند. اینجا (پراکسیِ سیستم) xray برای هر اتصال خطای
    // «Access is denied / not found» می‌دهد و هیچ قاعده‌ای مطابقت نمی‌کند — فقط
    // هزینه‌ی جست‌وجوی پروسه روی هر اتصال اضافه می‌شود. پس اضافه نمی‌شوند.
    let _ = apps;
    // ── بایپسِ ایران ──
    // ⚠️ دامنه را هرگز با DNSِ محلی resolve نکن تا geoip:ir روی آن جواب ندهد:
    // ISPهای ایران برای سایت‌های بلاک‌شده (اینستاگرام/فیسبوک/توییتر/…) پاسخِ محلی یا
    // مسموم برمی‌گردانند و با IPIfNonMatch آن IP «ایرانی» دیده می‌شد و سایتِ خارجی
    // مستقیم می‌رفت و باز نمی‌شد — یعنی همان «وصل شدم ولی انگار VPN خاموش است».
    // حالا فقط دامنه‌های .ir مستقیم می‌روند و geoip:ir (با AsIs) فقط مقصدهای IPِ خامِ
    // ایرانی را مستقیم می‌کند. مسیرِ TUN این مشکل را ندارد (DNS از تونل resolve می‌شود).
    if bypass_iran {
        rules.push(json!({ "type": "field", "domain": ["domain:ir"], "outboundTag": "direct" }));
        rules.push(json!({ "type": "field", "ip": ["geoip:ir"], "outboundTag": "direct" }));
    }
    // AsIs (مثلِ v2rayN): دامنه بدونِ resolve به سرور می‌رود و خودِ سرور آن را resolve می‌کند.
    let domain_strategy = "AsIs";
    // ترافیکِ ورودیِ آمار نباید از تونل برود — به خودِ سرویسِ metrics می‌رسد
    if metrics_port > 0 {
        rules.insert(0, json!({ "type": "field", "inboundTag": ["metrics_in"], "outboundTag": "metrics_in" }));
    }
    let mut inbounds = vec![json!({
        "tag": "in", "listen": "127.0.0.1", "port": port, "protocol": "mixed",
        "settings": { "auth": "noauth", "udp": true, "allowTransparent": false },
        // routeOnly مثلِ v2rayN: دامنهٔ sniff‌شده فقط برای قاعده‌های مسیریابی استفاده
        // می‌شود و مقصدِ اصلی (همان چیزی که برنامه خواسته) دست‌نخورده می‌ماند.
        // quic از destOverride حذف شد: UDP/443 با قاعدهٔ پایین بلاک می‌شود، پس
        // sniffِ QUIC هیچ تصمیمی عوض نمی‌کند و فقط هر اتصال را کمی کندتر می‌کرد.
        "sniffing": { "enabled": true, "destOverride": ["http", "tls"], "routeOnly": true }
    })];
    if metrics_port > 0 {
        inbounds.push(json!({ "tag": "metrics_in", "listen": "127.0.0.1", "port": metrics_port,
                              "protocol": "dokodemo-door", "settings": { "address": "127.0.0.1" } }));
    }
    Some(json!({
        // لاگِ دسترسی: برای «فعالیتِ اینترنت» (چه سایتی باز می‌شود). فقط محلی و
        // موقتی است و موقعِ قطع پاک می‌شود.
        "log": { "loglevel": "warning", "access": access_log_path().to_string_lossy() },
        // DoH روی 1.1.1.1 اول است چون DNSِ محلیِ همراه‌اول مسموم است و دامنهٔ سرورها
        // (workers.dev و…) را به IPِ جعلی می‌برد؛ اگر DoH جواب نداد resolverِ سیستم پشتیبان است.
        // queryStrategy: فقط A بپرس (نه AAAA) — هر lookup یک رفت‌وبرگشت کمتر می‌شود
        "dns": { "servers": ["https+local://1.1.1.1/dns-query", "localhost"],
                 "queryStrategy": "UseIPv4" },
        "inbounds": inbounds,
        "outbounds": outs,
        "routing": { "domainStrategy": domain_strategy, "rules": rules },
        // آمارِ مصرفِ داده: xray یک endpointِ سبکِ HTTP می‌دهد (/debug/vars) — بدونِ gRPC.
        // این همان چیزی است که «مصرفِ داده»ی پایینِ صفحه را واقعی می‌کند.
        "stats": {},
        "metrics": { "tag": "metrics_in" },
        "policy": { "system": { "statsOutboundUplink": true, "statsOutboundDownlink": true } }
    }))
}

// ==========================================================================
//   TUN / حالتِ گیم  (sing-box + WinTun) — کلِ ترافیکِ سیستم از تونل، نه فقط مرورگر
//   معماری: خودِ sing-box کانفیگ را native می‌گیرد (نه tun→socks→xray) تا حلقه‌ی
//   routing نسازد؛ sing-box آدرسِ سرور را خودش bypass می‌کند. نیاز به دسترسیِ ادمین.
// ==========================================================================

// TLS/uTLS برای sing-box از پارامترهای لینک
fn sb_tls(sec: &str, p: &HashMap<String, String>, sni_default: &str) -> Option<Value> {
    let sec = sec.to_lowercase();
    if !(sec == "tls" || sec == "xtls" || sec == "reality") { return None; }
    let fp = if g(p, "fp").is_empty() { "chrome" } else { g(p, "fp") };
    let sni = if !g(p, "sni").is_empty() { g(p, "sni") }
        else if !g(p, "host").is_empty() { g(p, "host") } else { sni_default };
    let mut tls = json!({ "enabled": true, "utls": { "enabled": true, "fingerprint": fp } });
    if !sni.is_empty() { tls["server_name"] = json!(sni); }
    if !g(p, "alpn").is_empty() && sec != "reality" {
        tls["alpn"] = json!(g(p, "alpn").split(',').collect::<Vec<_>>());
    }
    // لینکِ سرور نباید بتواند اعتبارسنجیِ TLS را بی‌صدا خاموش کند.
    // گواهیِ نامعتبر باعث شکست اتصال می‌شود، اما MITM پذیرفته نمی‌شود.
    if sec == "reality" {
        let mut r = json!({ "enabled": true });
        if !g(p, "pbk").is_empty() { r["public_key"] = json!(g(p, "pbk")); }
        if !g(p, "sid").is_empty() { r["short_id"] = json!(g(p, "sid")); }
        tls["reality"] = r;
    }
    // ECH — Encrypted Client Hello: SNI از دیدِ ISP/DPI رمز می‌شود (sing-box دارد؛
    // کلید از DNS یا پارامترِ ech= لینک). اگر سرور ECH نداشته باشد خودش fallback می‌کند.
    if g(p, "ech") == "1" || !g(p, "echconfig").is_empty() {
        let mut e = json!({ "enabled": true });
        let ec = g(p, "echconfig");
        if !ec.is_empty() { e["config"] = json!(ec); }
        tls["ech"] = e;
    }
    Some(tls)
}

fn sb_transport(net: &str, p: &HashMap<String, String>, host_default: &str) -> Option<Value> {
    match net {
        "ws" => {
            let path = if g(p, "path").is_empty() { "/" } else { g(p, "path") };
            let mut w = json!({ "type": "ws", "path": path });
            let h = if !g(p, "host").is_empty() { g(p, "host") } else { host_default };
            if !h.is_empty() { w["headers"] = json!({ "Host": h }); }
            Some(w)
        }
        "grpc" => {
            let sn = if !g(p, "serviceName").is_empty() { g(p, "serviceName") } else { g(p, "path") };
            Some(json!({ "type": "grpc", "service_name": sn }))
        }
        "h2" | "http" => {
            let mut hh = json!({ "type": "http" });
            if !g(p, "path").is_empty() { hh["path"] = json!(g(p, "path")); }
            let h = if !g(p, "host").is_empty() { g(p, "host") } else { host_default };
            if !h.is_empty() { hh["host"] = json!([h]); }
            Some(hh)
        }
        // ⚠️ sing-box 1.13 ترنسپورتِ xhttp ندارد (تست شد) — لینک‌های XHTTP باید با
        // هستهٔ xray بروند؛ اینجا None برمی‌گردانیم تا مسیر TUN پیام مناسب بدهد.
        // (در حالت پراکسی، xray کامل پشتیبانی دارد.)
        _ => None, // tcp = بدونِ transport
    }
}

// لینک → outboundِ sing-box (موازیِ link_to_outbound ولی فرمتِ sing-box)
pub fn singbox_outbound(link: &str) -> Option<Value> {
    let low = link.to_lowercase();
    // XHTTP فقط در xray پشتیبانی می‌شود (sing-box 1.13 ندارد — تست شد).
    // None → TUN پیامِ «این کانفیگ برای TUN پشتیبانی نمی‌شود» می‌دهد؛ پراکسی با xray کار می‌کند.
    if low.contains("type=xhttp") || low.contains("type=splithttp") { return None; }
    if low.starts_with("vmess://") {
        let j: Value = serde_json::from_str(&b64_str(&link[8..])).ok()?;
        let add = j.get("add")?.as_str()?.to_string();
        let port: u64 = j.get("port").and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))?;
        if add.is_empty() || port == 0 { return None; }
        let net = j.get("net").and_then(|v| v.as_str()).unwrap_or("tcp");
        let tlsv = j.get("tls").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        let sec = if tlsv == "tls" || tlsv == "reality" { "tls" } else { "none" };
        let gs = |k: &str| j.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let mut p = HashMap::new();
        for (a, b) in [("path", gs("path")), ("host", gs("host")), ("sni", gs("sni")),
            ("serviceName", gs("path")), ("alpn", gs("alpn")), ("fp", gs("fp"))] { p.insert(a.to_string(), b); }
        // allowInsecure در لینک‌های VMess نادیده گرفته می‌شود؛ TLS باید اعتبارسنجی شود.
        let aid: u64 = j.get("aid").and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))).unwrap_or(0);
        let scy = gs("scy"); let scy = if scy.is_empty() { "auto".into() } else { scy };
        let mut o = json!({ "type": "vmess", "tag": "proxy", "server": add, "server_port": port,
            "uuid": j.get("id")?.as_str()?, "alter_id": aid, "security": scy, "packet_encoding": "xudp" });
        if let Some(t) = sb_tls(sec, &p, &add) { o["tls"] = t; }
        if let Some(tr) = sb_transport(net, &p, &add) { o["transport"] = tr; }
        return Some(o);
    }
    if low.starts_with("vless://") {
        let u = url::Url::parse(link).ok()?;
        let uid = u.username(); let add = u.host_str()?.to_string(); let port = u.port()?;
        if uid.is_empty() { return None; }
        let p = parse_qs(u.query().unwrap_or(""));
        let net = if g(&p, "type").is_empty() { "tcp" } else { g(&p, "type") };
        let sec = if g(&p, "security").is_empty() { "none" } else { g(&p, "security") };
        // packet_encoding=xudp: UDPِ بازی/برنامه‌ها را بهینه از پراکسی رد می‌کند (full-cone NAT، کم‌تأخیر)
        let mut o = json!({ "type": "vless", "tag": "proxy", "server": add, "server_port": port, "uuid": uid, "packet_encoding": "xudp" });
        // flow (xtls-rprx-vision) فقط با tcp/reality معتبر است، با ws/grpc نه
        if !g(&p, "flow").is_empty() && (net == "tcp" || net == "raw") { o["flow"] = json!(g(&p, "flow")); }
        if let Some(t) = sb_tls(sec, &p, &add) { o["tls"] = t; }
        if let Some(tr) = sb_transport(net, &p, &add) { o["transport"] = tr; }
        return Some(o);
    }
    if low.starts_with("trojan://") {
        let u = url::Url::parse(link).ok()?;
        let pwd = urlencoding::decode(u.username()).map(|c| c.into_owned()).unwrap_or_default();
        let add = u.host_str()?.to_string(); let port = u.port()?;
        if pwd.is_empty() { return None; }
        let p = parse_qs(u.query().unwrap_or(""));
        let net = if g(&p, "type").is_empty() { "tcp" } else { g(&p, "type") };
        let sec = if g(&p, "security").is_empty() { "tls" } else { g(&p, "security") };
        let mut o = json!({ "type": "trojan", "tag": "proxy", "server": add, "server_port": port, "password": pwd });
        if let Some(t) = sb_tls(sec, &p, &add) { o["tls"] = t; }
        if let Some(tr) = sb_transport(net, &p, &add) { o["transport"] = tr; }
        return Some(o);
    }
    if low.starts_with("ss://") {
        let ob = link_to_outbound(link)?; // پارسِ ss را دوباره ننویس، از همان استفاده کن
        let s = &ob["settings"]["servers"][0];
        return Some(json!({ "type": "shadowsocks", "tag": "proxy",
            "server": s["address"], "server_port": s["port"], "method": s["method"], "password": s["password"] }));
    }
    // Hysteria2 (hy2/hysteria2) — مبتنی بر QUIC/UDP: بهترین برای بازی (کنترلِ ازدحام، جبرانِ پکت‌لاس)
    if low.starts_with("hysteria2://") || low.starts_with("hy2://") {
        let u = url::Url::parse(link).ok()?;
        let pwd = urlencoding::decode(u.username()).map(|c| c.into_owned()).unwrap_or_default();
        let add = u.host_str()?.to_string(); let port = u.port()?;
        if add.is_empty() { return None; }
        let p = parse_qs(u.query().unwrap_or(""));
        let sni = if !g(&p, "sni").is_empty() { g(&p, "sni") } else { &add };
        let mut tls = json!({ "enabled": true, "server_name": sni });
        if !g(&p, "alpn").is_empty() { tls["alpn"] = json!(g(&p, "alpn").split(',').collect::<Vec<_>>()); }
        let mut o = json!({ "type": "hysteria2", "tag": "proxy", "server": add, "server_port": port, "password": pwd, "tls": tls });
        // obfs (salamander) اگر بود
        if g(&p, "obfs").eq_ignore_ascii_case("salamander") && !g(&p, "obfs-password").is_empty() {
            o["obfs"] = json!({ "type": "salamander", "password": g(&p, "obfs-password") });
        }
        return Some(o);
    }
    // TUIC — مبتنی بر QUIC/UDP: عالی برای بازی (BBR + رله‌ی native UDP)
    if low.starts_with("tuic://") {
        let u = url::Url::parse(link).ok()?;
        let uuid = urlencoding::decode(u.username()).map(|c| c.into_owned()).unwrap_or_default();
        let pwd = urlencoding::decode(u.password().unwrap_or("")).map(|c| c.into_owned()).unwrap_or_default();
        let add = u.host_str()?.to_string(); let port = u.port()?;
        if uuid.is_empty() { return None; }
        let p = parse_qs(u.query().unwrap_or(""));
        let sni = if !g(&p, "sni").is_empty() { g(&p, "sni") } else { &add };
        let alpn: Vec<&str> = if g(&p, "alpn").is_empty() { vec!["h3"] } else { g(&p, "alpn").split(',').collect() };
        let tls = json!({ "enabled": true, "server_name": sni, "alpn": alpn });
        let cc = if g(&p, "congestion_control").is_empty() { "bbr" } else { g(&p, "congestion_control") };
        let mode = if g(&p, "udp_relay_mode").is_empty() { "native" } else { g(&p, "udp_relay_mode") };
        return Some(json!({ "type": "tuic", "tag": "proxy", "server": add, "server_port": port,
            "uuid": uuid, "password": pwd, "congestion_control": cc, "udp_relay_mode": mode, "tls": tls }));
    }
    // AnyTLS — ضدِ اثرِ انگشتِ TLS-in-TLS (پدینگ + چندپlex). sing-box client دارد.
    // فرمتِ لینک: anytls://password@host:port?sni=... (insecure در صورتِ وجود نادیده گرفته می‌شود)
    if low.starts_with("anytls://") {
        let u = url::Url::parse(link).ok()?;
        let pwd = urlencoding::decode(u.username()).map(|c| c.into_owned()).unwrap_or_default();
        let add = u.host_str()?.to_string(); let port = u.port()?;
        if pwd.is_empty() || add.is_empty() { return None; }
        let p = parse_qs(u.query().unwrap_or(""));
        let sni = if !g(&p, "sni").is_empty() { g(&p, "sni") } else { &add };
        let mut o = json!({ "type": "anytls", "tag": "proxy", "server": add, "server_port": port,
            "password": pwd });
        // anytls بدونِ TLS رد می‌شود («TLS required») — همیشه TLS روشن است
        let tls = json!({ "enabled": true, "server_name": sni });
        o["tls"] = tls;
        return Some(o);
    }
    None
}

// پروتکل‌هایی که فقط sing-box می‌فهمد (xray نه) — QUIC/UDP-محور، عالی برای بازی
fn is_singbox_only(link: &str) -> bool {
    let l = link.to_lowercase();
    l.starts_with("hysteria2://") || l.starts_with("hy2://") || l.starts_with("tuic://")
        || l.starts_with("wg://") || l.starts_with("anytls://")
}

// پرچم‌های allowInsecure/insecure فقط برای هشدار به کاربر شناسایی می‌شوند.
// لینکِ واردشده نباید بتواند اعتبارسنجیِ گواهیِ TLS را بی‌صدا خاموش کند.
fn link_wants_insecure(link: &str) -> bool {
    let t = link.trim();
    let l = t.to_lowercase();
    if l.starts_with("vmess://") {
        if let Ok(j) = serde_json::from_str::<Value>(&b64_str(&t[8..])) {
            let v = &j["allowInsecure"];
            return v.as_bool().unwrap_or(false)
                || v.as_str().map(|s| s == "1" || s.eq_ignore_ascii_case("true")).unwrap_or(false);
        }
        return false;
    }
    l.contains("allowinsecure=1") || l.contains("allowinsecure=true")
        || l.contains("insecure=1") || l.contains("insecure=true")
        || l.contains("allow_insecure=1") || l.contains("allow_insecure=true")
}

// آیا این کانفیگ با sing-box بالا بیاید؟ (هستهٔ xray نمی‌تواند یا نباید بشود)
fn needs_singbox(link: &str) -> bool {
    // فقط پروتکل‌هایی که Xray پشتیبانی نمی‌کند به sing-box می‌روند.
    // allowInsecure باعث انتخابِ sing-box نمی‌شود؛ هر دو هسته باید TLS را validate کنند.
    is_wireguard(link) || is_singbox_only(link)
}

// آیا Fragment (ضدِ DPI با finalmask) برای این کانفیگ معنا دارد؟
// روی hy2/tuic/wg (sing-box) اصلاً معادل ندارد و روی ترنسپورت‌های UDP-محور
// (mKCP/QUIC) یا خطا می‌دهد یا اتصال را می‌شکند؛ قبلاً همین باعث می‌شد بعضی
// کانفیگ‌ها با روشن‌کردنِ دکمهٔ DPI قطع شوند.
fn frag_ok_for(link: &str) -> bool {
    if is_wireguard(link) || is_singbox_only(link) { return false; }
    let l = link.to_lowercase();
    !(l.contains("type=kcp") || l.contains("type=mkcp") || l.contains("type=quic")
      || l.contains("network=kcp") || l.contains("network=quic"))
}

// کانفیگِ پراکسیِ محلیِ sing-box (mixed inbound، بدونِ TUN، بدونِ ادمین) — برای وصل/تستِ hy2/tuic
fn build_singbox_proxy_config(link: &str, port: u16, mport: u16, apps: &[String]) -> Option<Value> {
    let ob = singbox_outbound(link)?;
    let mut cfg = json!({
        "log": { "level": "info", "timestamp": true, "output": access_log_path().to_string_lossy() },
        "dns": {
            "servers": [
                // Bootstrap فقط برای resolve کردنِ hostname سرورِ VPN است؛ مستقیم به IP وصل می‌شود
                // تا DNS مسمومِ اپراتور، خودِ اتصالِ تونل را از ابتدا خراب نکند.
                { "tag": "bootstrap-dns", "type": "https", "server": "1.1.1.1",
                  "server_port": 443, "path": "/dns-query",
                  "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "direct" },
                // DNS سایت‌های کاربر از داخلِ تونل می‌رود؛ به bootstrap متکی نیست.
                { "tag": "proxy-dns", "type": "https", "server": "1.1.1.1",
                  "server_port": 443, "path": "/dns-query",
                  "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "proxy" },
                { "tag": "local-dns", "type": "local" }
            ],
            "final": "proxy-dns", "strategy": "prefer_ipv4"
        },
        "inbounds": [{ "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": port }],
        "outbounds": [ ob, { "type": "direct", "tag": "direct" } ],
        "route": {
            "final": "proxy", "default_domain_resolver": { "server": "bootstrap-dns" },
            "rules": [
                // sniff لازم است وگرنه قاعده‌ی «protocol: dns» تشخیص داده نمی‌شود و
                // DNSِ برنامه‌ها به‌جای hijack، خام از تونل می‌رود (کندتر و بی‌کش)
                { "action": "sniff" },
                { "protocol": "dns", "action": "hijack-dns" },
                // LAN/پرینتر همیشه مستقیم (برنامه‌های SOCKS-محور هم شبکه‌ی محلی را نشکنند)
                { "ip_is_private": true, "outbound": "direct" },
                { "network": "udp", "port": 443, "action": "reject" }
            ]
        }
    });
    // ── per-app: قاعده‌ی پروسه پیش از بلاکِ QUIC و بعد از شبکه‌ی محلی ──
    let app_rules = app_rules_singbox(apps, "proxy");
    if !app_rules.is_empty() {
        cfg["route"]["find_process"] = json!(true);
        if let Some(rs) = cfg.pointer_mut("/route/rules").and_then(|r| r.as_array_mut()) {
            for (i, r) in app_rules.into_iter().enumerate() { rs.insert(3 + i, r); }
        }
    }
    // آمارِ مصرف برای hy2/tuic/wg: sing-box معادلِ /debug/varsِ xray را ندارد،
    // ولی clash_api عددِ up/down را روی /traffic می‌دهد (usage() تجمعی‌اش می‌کند).
    // قبلاً این کانفیگ‌ها هیچ آماره‌ای نداشتند و «مصرف/سرعت» همیشه 0.0 می‌ماند.
    if mport > 0 {
        cfg["experimental"] = json!({ "clash_api": {
            "external_controller": format!("127.0.0.1:{mport}"), "secret": ""
        } });
    }
    Some(cfg)
}

// کانفیگِ TUN برای sing-box 1.13 (اسکیمای جدید: dns type-based + default_domain_resolver)
// قواعدِ per-app (پرفراپ): برنامه → proxy / direct / block.
// فرمتِ ذخیره: هر قاعده «<مقدار>:<mode>:<kind>» است:
//   kind = n → process_name (chrome.exe)   |   kind = p → process_path_regex
//   mode = p/d/b  (proxy/direct/block). «سیستم» یعنی بدونِ قاعده — ذخیره نمی‌شود.
fn re_escape(s: &str) -> String {
    s.chars().map(|c| if "\\.^$|?*+()[]{}".contains(c) { format!("\\{c}") } else { c.to_string() }).collect()
}

// تجزیهٔ قاعده — از راست، چون مسیرِ ویندوز خودش «:» دارد (C:\…).
// قبلاً از چپ split می‌شد و قاعده‌های مسیری (کلیدِ اصلیِ per-app) کامل دور
// ریخته می‌شدند: "C:\App\a.exe:p:p" → ["C", "\\App\\a.exe", "p", "p"] → continue.
fn parse_app_rule(s: &str) -> Option<(String, String, String)> {
    let parts: Vec<&str> = s.trim().rsplitn(3, ':').collect();
    match parts.as_slice() {
        [k, m, v] if (*k == "n" || *k == "p") && matches!(*m, "p" | "d" | "b") =>
            Some((v.to_string(), m.to_string(), k.to_string())),
        // فرمتِ کوتاهِ قدیمی: "chrome.exe:p"
        [m, v] if matches!(*m, "p" | "d" | "b") =>
            Some((v.to_string(), m.to_string(), "n".to_string())),
        _ => None,
    }
}

fn app_rule_entries(specs: &[String]) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    let (mut px, mut dr, mut bl) = (vec![], vec![], vec![]);
    for s in specs {
        let Some((val, mode, kind)) = parse_app_rule(s) else { continue };
        let (val, mode, kind) = (val.trim(), mode.as_str(), kind.as_str());
        if val.is_empty() { continue; }
        let rule = if kind == "p" {
            // مسیرِ کامل → regex با case-insensitive (UWPها مسیرشان WindowsApps است)
            json!({ "process_path_regex": [format!("(?i){}", re_escape(val))] })
        } else {
            let name = val.to_string();
            if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-') { continue; }
            let mut names = vec![name.clone()];
            let low = name.to_lowercase();
            if low != name && low.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-') {
                names.push(low);
            }
            json!({ "process_name": names })
        };
        // ── outbound/action را بر اساسِ mode اضافه کن تا قاعده واقعاً اعمال شود ──
        // قبلاً این فیلد نبود و قاعده‌ها (direct/block) به final (proxy) می‌افتادند،
        // در نتیجه «بلاک/مستقیم» کار نمی‌کرد و همه‌چیز از تونل می‌رفت — حتی
        // دیسکورد هم تحتِ تأثیرِ قاعدهٔ دیگری قرار می‌گرفت.
        match mode {
            "p" => { let mut r = rule; r["outbound"] = json!("proxy"); px.push(r); }
            "d" => { let mut r = rule; r["outbound"] = json!("direct"); dr.push(r); }
            "b" => { let mut r = rule; r["action"] = json!("reject"); bl.push(r); }
            _ => {}
        }
    }
    (px, dr, bl)
}

// ── per-app در حالتِ پراکسیِ سیستم (xray یا sing-box با اینباندِ mixed) ──
// TUN قاعده‌ی process_path_regex دارد، ولی هسته‌های حالتِ پراکسی فقط نامِ پروسه را
// می‌شناسند (xray: فیلدِ process، بدونِ .exe؛ sing-box: process_name). پس از مسیرِ
// کامل، نامِ فایل را درمی‌آوریم و هم نام و هم مسیرِ اسلش‌خورده را می‌دهیم تا اگر
// نسخه‌ی هسته مسیر را نفهمد، با نام هم بگیرد.
fn app_rule_names(specs: &[String]) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (mut px, mut dr, mut bl): (Vec<String>, Vec<String>, Vec<String>) = (vec![], vec![], vec![]);
    for s in specs {
        let Some((val, mode, kind)) = parse_app_rule(s) else { continue };
        let val = val.trim();
        if val.is_empty() { continue; }
        let file = if kind == "p" { val.rsplit(['\\', '/']).next().unwrap_or(val) } else { val };
        let full = file.trim().to_string();
        if full.is_empty() || full.len() > 120 { continue; }
        let ok = |v: &str| !v.is_empty() && v.chars().all(|c|
            c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ' | '!' | '(' | ')'));
        if !ok(&full) { continue; }
        let mut vals = vec![full.clone()];
        // حروفِ کوچک (برای هسته‌های حساس به بزرگی)
        let low = full.to_lowercase();
        if low != full && ok(&low) && !vals.iter().any(|x| x == &low) { vals.push(low); }
        // نام بدونِ .exe (xray در حالتِ نام، .exe را نادیده می‌گیرد)
        let full_low = full.to_lowercase();
        if full_low.ends_with(".exe") {
            let stem = &full[..full.len() - 4];
            if ok(stem) && !vals.iter().any(|x| x == stem) { vals.push(stem.to_string()); }
            let stem_low = stem.to_lowercase();
            if stem_low != stem && ok(&stem_low) && !vals.iter().any(|x| x == &stem_low) { vals.push(stem_low); }
        }
        if kind == "p" {
            let p = val.replace('\\', "/");
            if !p.contains('"') && !p.chars().any(|c| c.is_control()) {
                if !vals.iter().any(|x| x == &p) { vals.push(p.clone()); }
                let pl = p.to_lowercase();
                if pl != p && !vals.iter().any(|x| x == &pl) { vals.push(pl); }
            }
        }
        let bucket = match mode.as_str() { "p" => &mut px, "d" => &mut dr, "b" => &mut bl, _ => continue };
        for v in vals { if !bucket.iter().any(|x| x == &v) { bucket.push(v); } }
    }
    (px, dr, bl)
}

// قاعده‌های per-app برای sing-box (پراکسیِ hy2/tuic/wg) — با find_process فعال
fn app_rules_singbox(specs: &[String], tunnel_tag: &str) -> Vec<Value> {
    let (px, dr, bl) = app_rule_names(specs);
    let mut out = vec![];
    if !bl.is_empty() { out.push(json!({ "process_name": bl, "action": "reject" })); }
    if !px.is_empty() { out.push(json!({ "process_name": px, "outbound": tunnel_tag })); }
    if !dr.is_empty() { out.push(json!({ "process_name": dr, "outbound": "direct" })); }
    out
}

// دامنه‌های پرکاربردِ ایرانی که پسوندِ .ir ندارند — برای مسیرِ direct در TUN.
// تطبیق با نامِ دامنه انجام می‌شود (بدونِ resolve) تا هر اتصال DNSِ اضافه نخورد.
const IR_DOMAINS: &[&str] = &[
    "digikala.com", "aparat.com", "varzesh3.com", "torob.com", "eitaa.com",
    "bale.ai", "soroush.app", "virgool.io", "dalfak.com", "jabama.com",
    "khanoumi.com", "digiato.com", "ninisite.com", "beytoote.com", "yektanet.com",
    "mehrnews.com", "tejaratnews.com", "pelak.io", "snapp.ir", "tapsi.ir",
    "divar.ir", "shad.ir", "balad.ir", "cafebazaar.ir", "myket.ir",
    "mci.ir", "irancell.ir", "rightel.ir", "shatel.ir", "isna.ir",
    "irna.ir", "tabnak.ir", "hamshahrionline.ir", "zoomit.ir", "ostadkar.ir",
    "khabaronline.ir", "filmnet.ir", "namava.ir",
];

// chain_port > 0 یعنی Fragment روشن است و ترافیک از یک xrayِ محلی رد می‌شود
// (sing-box خودش finalmask ندارد). آن xray پروتکلِ واقعی را به سرور می‌برد.
// پروبِ حجمی: بعضی نت‌ها (مثلِ همراه‌اول) دست‌دهی و پاسخِ کوچک (204) را رد می‌کنند
// ولی اتصال بعد از چند ده کیلوبایت یخ می‌زند. پس باید واقعاً ۶۴KB رد شود.
fn probe_volume(port: Option<u16>) -> bool {
    use std::io::Read;
    const NEED: u64 = 64 * 1024;
    for url in [
        "https://speed.cloudflare.com/__down?bytes=65536",
        "https://ajax.googleapis.com/ajax/libs/jquery/3.7.1/jquery.min.js",
    ] {
        let mut b = ureq::AgentBuilder::new().timeout(Duration::from_secs(10));
        if let Some(p) = port {
            let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{p}")) else { return false };
            b = b.proxy(px);
        }
        let Ok(r) = b.build().get(url).call() else { continue };
        let mut body = r.into_reader().take(NEED);
        if std::io::copy(&mut body, &mut std::io::sink()).map(|n| n >= NEED).unwrap_or(false) { return true; }
    }
    false
}

// ── عیب‌یابی: برگرداندنِ اینترنتِ ویندوز ──
pub fn repair_network(deep: bool) -> Result<String, String> {
    // اگر نشست فعالی داریم، خودِ disconnect مالکیتِ پراکسی را بررسی و snapshot را برمی‌گرداند.
    // بازیابیِ legacy فقط برای اجرایِ قبلیِ crash است؛ اجرای دوبارهٔ آن بعد از disconnect
    // ممکن است یک پراکسیِ دستیِ تازهٔ کاربر را با snapshot قدیمی overwrite کند.
    let (had_active_session, had_tun_session) = {
        let g = eng().lock().unwrap();
        (g.connected, g.sb.is_some())
    };
    disconnect();
    // disconnect پراکسیِ سیستم را فقط برای حالتِ proxy برمی‌گرداند؛ TUN ممکن است
    // هم‌زمان با یک loopback قدیمیِ باقی‌مانده اجرا شده باشد، پس stale را هم بررسی کن.
    if (!had_active_session || had_tun_session) && !restore_proxy_if_stale() {
        return Err("بازیابیِ پراکسیِ ویندوز انجام نشد؛ marker نگه داشته شد تا بعداً دوباره تلاش شود".into());
    }
    refresh_inet();
    let _ = Command::new("ipconfig").arg("/flushdns").creation_flags(NOWIN).output();

    // مقادیرِ Game Boost فقط وقتی state باقی مانده باشد بازیابی می‌شوند؛ در این حالت UAC لازم است.
    if let Err(e) = restore_gameboost_state() {
        log(format!("⚠️ بازیابیِ Game Boost کامل نشد: {e}"));
        return Err(format!("بازیابیِ تنظیماتِ Game Boost کامل نشد: {e}"));
    }

    if deep {
        let Some(h) = spawn_elevated(std::path::Path::new("cmd.exe"),
            "/c netsh winsock reset && netsh int ip reset && ipconfig /flushdns")
        else { return Err("دسترسیِ ادمین رد شد".into()) };
        let wait = unsafe { WaitForSingleObject(h as *mut _, 45_000) };
        let mut exit_code = u32::MAX;
        let got_exit_code = wait == 0 && unsafe { GetExitCodeProcess(h as *mut _, &mut exit_code) } != 0;
        unsafe { CloseHandle(h as *mut _); }
        if wait == 0x0000_0102 {
            return Err("ریستِ شبکه هنوز تمام نشده؛ پنجرهٔ ادمین را بررسی کن و دوباره وضعیت را تست کن".into());
        }
        if wait != 0 || !got_exit_code {
            return Err("نتوانستم پایانِ دستورهای ریستِ شبکه را تأیید کنم".into());
        }
        if exit_code != 0 {
            return Err(format!("یکی از دستورهای ریستِ شبکه با کد {exit_code} خطا داد؛ سایر تنظیمات را دستی تغییر ندادم"));
        }
        log("🛠 ریستِ کاملِ شبکه اجرا شد — ویندوز را ری‌استارت کن");
        return Ok("restart".into());
    }
    log("🛠 تعمیرِ اینترنت انجام شد");
    Ok("ok".into())
}

fn build_tun_config_apps(link: &str, game: bool, bypass_iran: bool, apps: &[String], chain_port: u16) -> Option<Value> {
    let ob = if chain_port > 0 {
        json!({ "type": "socks", "tag": "proxy", "server": "127.0.0.1",
                "server_port": chain_port, "version": "5" })
    } else {
        singbox_outbound(link)?
    };
    // استکِ TUN:
    //   system → ترجمه با استکِ خودِ ویندوز: سریع‌ترین برای TCP (دانلود/وب)
    //   mixed  → TCP با system + UDP با gVisor: هم سرعتِ system، هم UDPِ پایدار برای
    //            تماسِ دیسکورد/بازی. قبلاً پیش‌فرض gvisor بود که TCP را کندتر می‌کرد.
    // MTU محافظه‌کارانه برای شبکه‌های موبایل/تونل‌شده؛ 1500 در بعضی مسیرهای
    // cellular باعث packet fragmentation یا PMTU black-hole می‌شود.
    // گیم: system stack + همین MTU پایین‌تر برای کاهشِ فرگمنت/جیتر.
    let stack = if game { "system" } else { "mixed" };
    let mtu = 1400;
    let mut rules = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
        json!({ "ip_is_private": true, "outbound": "direct" }),
        // پخشِ محلی/چندپخشی هم مستقیم (وگرنه بعضی برنامه‌ها گیر می‌کنند)
        json!({ "ip_cidr": ["224.0.0.0/3", "255.255.255.255/32"], "outbound": "direct" }),
    ];
    if chain_port > 0 {
        // ⚠️ حلقه‌گیری: خودِ xrayِ زنجیره باید *مستقیم* برود وگرنه ترافیکش دوباره
        // وارد tun می‌شود و به همان socks برمی‌گردد. با تطبیقِ نامِ پروسه، نیازی به
        // resolve کردنِ IPِ سرور و قاعده‌ی /۳۲ نیست.
        rules.insert(2, json!({ "process_name": ["xray.exe"], "outbound": "direct" }));
    }
    // ── پرفراپ: قواعدِ per-app قبل از بقیه (اولویت دارند) ──
    // هر قاعده یک rule کامل است (process_name یا process_path_regex برای UWP).
    let (mut px, mut dr, mut bl) = app_rule_entries(apps);
    // find_process روی ویندوز برای هر اتصالِ تازه یک lookup روی جدولِ پروسه‌های سیستم
    // می‌زند؛ فقط وقتی قاعدهٔ پروسه‌ای/زنجیرهٔ Fragment داریم روشنش می‌کنیم.
    let need_proc = chain_port > 0 || !px.is_empty() || !dr.is_empty() || !bl.is_empty();
    if !bl.is_empty() { rules.append(&mut bl); }
    if !px.is_empty() { rules.append(&mut px); }
    if !dr.is_empty() {
        rules.append(&mut dr);
        // DNSِ برنامه‌های direct هم باید مستقیم resolve شود وگرنه IP تونل می‌گیرند
        let mut names: Vec<String> = vec![];
        let mut paths: Vec<String> = vec![];
        for s in apps {
            let Some((v, m, k)) = parse_app_rule(s) else { continue };
            if m != "d" { continue; }
            let v = v.trim().to_string();
            if v.is_empty() { continue; }
            if k == "p" { paths.push(format!("(?i){}", re_escape(&v))); } else {
                names.push(v.clone());
                let low = v.to_lowercase();
                if low != v { names.push(low); }
            }
        }
        if !names.is_empty() {
            rules.push(json!({ "process_name": names, "protocol": "dns", "action": "hijack-dns" }));
        }
        if !paths.is_empty() {
            rules.push(json!({ "process_path_regex": paths, "protocol": "dns", "action": "hijack-dns" }));
        }
    }
    // ── دیسکورد ──
    // قاعدهٔ صریح نمی‌گذاریم: final همین‌جا "proxy" است، پس چت/ویس (UDP)/اسکرین‌شیر/گیف
    // و مدیا همه از تونل می‌روند. قاعدهٔ process_name فقط find_process را روی همهٔ
    // اتصال‌ها روشن می‌کرد و سرعتِ مرور را کم می‌کرد (علی: «همه‌چیز کندتر شد»).
    // بایپسِ ایران: سایت‌های ایرانی مستقیم بروند (سریع‌تر + نیم‌بها + سرور لو نرود).
    // قبلاً قاعدهٔ `rule_set: geoip-ir` هم بود: برای *هر* اتصالِ تازه sing-box باید
    // دامنه را resolve کند تا IP را با ستِ ایران بسنجد → یک DNSِ اضافه برای هر سایت و
    // کندیِ محسوس در TUN. حالا فقط با نامِ دامنه تطبیق می‌دهیم (بدونِ resolve) و
    // دامنه‌های پرکاربردِ ایرانی که .ir نیستند (دیجی‌کالا، آپارات، …) صریح آمده‌اند.
    let ir_sufs: Vec<String> = IR_DOMAINS.iter().map(|d| format!(".{d}")).collect();
    if bypass_iran {
        rules.push(json!({ "domain_suffix": [".ir"], "outbound": "direct" }));
        rules.push(json!({ "domain": IR_DOMAINS, "outbound": "direct" }));
        rules.push(json!({ "domain_suffix": ir_sufs, "outbound": "direct" }));
    }
    // ── QUIC (HTTP/3) را در TUN *بلاک نمی‌کنیم* ──
    // یک دور این کار را کردیم (به امیدِ سریع‌شدن) و نتیجه برعکس شد: یوتیوب/اینستاگرام و
    // بقیه که روی UDP/443 از تونل خوب کار می‌کردند مجبور می‌شدند به TCP برگردند؛
    // TCP از داخلِ تونل کندتر است و مرورگر هم اول چند تلاشِ QUIC می‌کند و معطل می‌ماند.
    // حالا UDP/443 مثلِ بقیهٔ ترافیک از تونل می‌رود (final=proxy + استکِ mixed).
    // در حالتِ پراکسی بلاکِ UDP/443 درست است (مرورگر خودش به TCP برمی‌گردد)، ولی در
    // TUN کلِ سیستم رد می‌شود و برنامه‌هایی مثلِ دیسکورد فالبک ندارند → قطع می‌شوند.
    // DNSِ دامنه‌های ایرانی هم محلی است: بدونِ رفت‌وبرگشتِ تونل و با IPِ درستِ داخلِ کشور
    // (اگر از DoHِ تونل گرفته شود، IPِ خارجی می‌آید و اتصالِ direct کند/مسدود می‌شود).
    let dns_rules = if bypass_iran {
        json!([
            { "domain_suffix": [".ir"], "server": "local-dns" },
            { "domain": IR_DOMAINS, "server": "local-dns" },
            { "domain_suffix": ir_sufs, "server": "local-dns" }
        ])
    } else { json!([]) };
    Some(json!({
        "log": { "level": "info", "timestamp": true, "output": access_log_path().to_string_lossy() },
        "dns": {
            "servers": [
                // Bootstrap فقط برای resolve کردنِ hostname سرورِ VPN است؛ مستقیم به IP وصل می‌شود
                // تا DNS مسمومِ اپراتور، خودِ اتصالِ تونل را از ابتدا خراب نکند.
                { "tag": "bootstrap-dns", "type": "https", "server": "1.1.1.1",
                  "server_port": 443, "path": "/dns-query",
                  "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "direct" },
                // DNS سایت‌های کاربر از داخلِ تونل می‌رود؛ به bootstrap متکی نیست.
                { "tag": "proxy-dns", "type": "https", "server": "1.1.1.1",
                  "server_port": 443, "path": "/dns-query",
                  "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "proxy" },
                { "tag": "local-dns", "type": "local" }
            ],
            // IPv6 پشتیبانی: AAAA هم resolve می‌شود و از تونل (fdfe:…/126) رد می‌شود.
            // strict_route روی tun کلِ ترافیکِ v6 را روی تونل نگه می‌دارد → leak نمی‌شود.
            // .ir با DNSِ محلی (بدونِ رفت‌وبرگشتِ تونل = سایت‌های ایرانی سریع‌تر)؛
            // بقیه از DNSِ داخلِ تونل تا ISP جوابِ مسموم برای سایت‌های فیلترشده ندهد.
            "rules": dns_rules, "final": "proxy-dns", "strategy": "prefer_ipv4"
        },
        "inbounds": [{
            "type": "tun", "tag": "tun-in",
            // ⚠️ هر دو خانواده: اگر فقط v4 بدهیم، ترافیکِ IPv6 از کارتِ واقعی
            // می‌رود → گوگل دو IP مختلف می‌بیند («unusual traffic … 5.x ≠ 51.x»)
            // و کپچا/بلاک می‌اندازد. با v6 روی تونل، همه‌چیز از یک خروجی می‌رود.
            "address": ["172.19.0.1/30", "fdfe:dcba:9876::1/126"],
            "mtu": mtu, "auto_route": true, "strict_route": false, "stack": stack,
            // ⚠️ strict_route روی ویندوز فیلترهای WFP (مسدودکردنِ DNSِ پورت ۵۳ و همهٔ ترافیکِ
            // غیرِ تونل) نصب می‌کند. وقتی sing-box با TerminateProcess بسته شود گاهی آن فیلترها
            // گیر می‌کنند و بعد از خاموش‌کردنِ TUN اینترنتِ کلِ سیستم قطع می‌شود (گزارشِ کاربر).
            // مسیرِ پیش‌فرضِ tun با metric=0 همچنان همه‌چیز را از تونل می‌برد و DNS هم hijack می‌شود.
        }],
        "outbounds": [ ob, { "type": "direct", "tag": "direct" } ],
        "route": {
            "auto_detect_interface": true, "final": "proxy",
            // فقط وقتی قاعدهٔ پروسه‌ای داریم (fragment chain / per-app)
            "find_process": need_proc,
            "default_domain_resolver": { "server": "bootstrap-dns" },
            "rules": rules
        }
    }))
}

// ---------- اجرای بالادست (ادمین) برای sing-box ----------
#[repr(C)]
struct ShExecInfoW {
    cb_size: u32, f_mask: u32, hwnd: *mut core::ffi::c_void,
    lp_verb: *const u16, lp_file: *const u16, lp_params: *const u16, lp_dir: *const u16,
    n_show: i32, h_inst: *mut core::ffi::c_void, lp_idlist: *mut core::ffi::c_void,
    lp_class: *const u16, hkey_class: *mut core::ffi::c_void, dw_hotkey: u32,
    h_icon: *mut core::ffi::c_void, h_process: *mut core::ffi::c_void,
}
#[link(name = "shell32")]
extern "system" { fn ShellExecuteExW(info: *mut ShExecInfoW) -> i32; }
#[link(name = "kernel32")]
extern "system" {
    fn TerminateProcess(h: *mut core::ffi::c_void, code: u32) -> i32;
    fn WaitForSingleObject(h: *mut core::ffi::c_void, ms: u32) -> u32;
    fn GetExitCodeProcess(h: *mut core::ffi::c_void, code: *mut u32) -> i32;
    fn CloseHandle(h: *mut core::ffi::c_void) -> i32;
}
fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}
// UAC می‌گیرد؛ None یعنی کاربر رد کرد یا خطا. با SEE_MASK_NOCLOSEPROCESS هندلِ پروسه را می‌گیریم.
fn spawn_elevated(exe: &std::path::Path, params: &str) -> Option<isize> {
    let verb = wide("runas");
    let file = wide(&exe.to_string_lossy());
    let par = wide(params);
    let mut info: ShExecInfoW = unsafe { std::mem::zeroed() };
    info.cb_size = std::mem::size_of::<ShExecInfoW>() as u32;
    info.f_mask = 0x0000_0040; // SEE_MASK_NOCLOSEPROCESS
    info.lp_verb = verb.as_ptr();
    info.lp_file = file.as_ptr();
    info.lp_params = par.as_ptr();
    info.n_show = 0; // SW_HIDE
    let ok = unsafe { ShellExecuteExW(&mut info) };
    if ok == 0 || info.h_process.is_null() { return None; }
    Some(info.h_process as isize)
}
fn handle_alive(h: isize) -> bool { unsafe { WaitForSingleObject(h as *mut _, 0) == 0x0000_0102 } } // WAIT_TIMEOUT
fn kill_handle(h: isize) { unsafe { TerminateProcess(h as *mut _, 0); CloseHandle(h as *mut _); } }

// ==========================================================================
//   گیم‌بوست — بهینه‌سازیِ شبکه‌ی سیستم موقعِ بازی (همه برگشت‌پذیر)
//   کاری که می‌کند (ادمین): (۱) کاهشِ تأخیر: NetworkThrottlingIndex=ffffffff،
//   SystemResponsiveness=0، خاموش‌کردنِ Nagle (TcpAckFrequency/TCPNoDelay) روی
//   کارت‌های فعال. (۲) آزادسازیِ پهنای باند: نگه‌داشتنِ موقتِ سرویس‌های آپدیت
//   (wuauserv, BITS, DoSvc). (۳) اختیاری: بالا بردنِ اولویتِ پروسه‌ی بازی به High.
//   موقعِ قطعِ گیم همه‌چیز از فایلِ state برمی‌گردد. اگر ناتمیز بسته شود:
//   تویک‌های رجیستری بی‌ضررند و آن سرویس‌ها خودشان on-demand دوباره روشن می‌شوند،
//   ضمناً اجرای بعدیِ گیم اول state کهنه را revert می‌کند.
//   نکته: اولویت‌دهیِ QoS به پکت‌ها روی اینترنت از سمتِ کلاینت شدنی نیست (روتر/ISP
//   تصمیم می‌گیرند)، پس آن را الکی وعده نمی‌دهیم.
// ==========================================================================
const GAMEBOOST_PS: &str = r#"param([string]$Cfg,[string]$SingBox,[string]$StopFlag,[string]$StateFile,[string]$GameExe="",[switch]$RecoverOnly,[string]$LegacyList="")
$ErrorActionPreference='Stop'
$mm='HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile'
$mmReg='HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile'
function Set-RegDword([string]$Key,[string]$Name,[object]$Value) {
  $number=[int64]$Value
  if($number -lt 0){ $number += 4294967296 }
  $data=('0x{0:X8}' -f ([uint32]$number))
  & reg.exe add $Key /v $Name /t REG_DWORD /d $data /f | Out-Null
  if($LASTEXITCODE -ne 0){ throw "Could not set registry value $Name" }
}
function Delete-RegValue([string]$Key,[string]$Name) {
  $null = & reg.exe query $Key /v $Name 2>$null
  if($LASTEXITCODE -eq 0){
    & reg.exe delete $Key /v $Name /f | Out-Null
    if($LASTEXITCODE -ne 0){ throw "Could not remove registry value $Name" }
  }
}
function Revert-Boost([string]$Path=$StateFile) {
  if(-not (Test-Path -LiteralPath $Path)){ return }
  $state=Get-Content -LiteralPath $Path -Raw | ConvertFrom-Json

  # v2 state records explicit existence flags; old state files are handled best-effort.
  $ntiExists = if($null -ne $state.PSObject.Properties['ntiExists']) { [bool]$state.ntiExists } else { $null -ne $state.nti }
  $srExists  = if($null -ne $state.PSObject.Properties['srExists'])  { [bool]$state.srExists }  else { $null -ne $state.sr }
  if($ntiExists){ Set-RegDword $mmReg 'NetworkThrottlingIndex' ([uint32]$state.nti) }
  else { Delete-RegValue $mmReg 'NetworkThrottlingIndex' }
  if($srExists){ Set-RegDword $mmReg 'SystemResponsiveness' ([uint32]$state.sr) }
  else { Delete-RegValue $mmReg 'SystemResponsiveness' }

  foreach($i in $state.ifaces){
    if(Test-Path -LiteralPath $i.path){
      $tafExists = if($null -ne $i.PSObject.Properties['tafExists']) { [bool]$i.tafExists } else { $null -ne $i.taf }
      $tndExists = if($null -ne $i.PSObject.Properties['tndExists']) { [bool]$i.tndExists } else { $null -ne $i.tnd }
      if($tafExists){ New-ItemProperty -LiteralPath $i.path -Name TcpAckFrequency -Value ([uint32]$i.taf) -PropertyType DWord -Force | Out-Null }
      else {
        $current=Get-ItemProperty -LiteralPath $i.path -ErrorAction Stop
        if($null -ne $current.PSObject.Properties['TcpAckFrequency']) { Remove-ItemProperty -LiteralPath $i.path -Name TcpAckFrequency -ErrorAction Stop }
      }
      if($tndExists){ New-ItemProperty -LiteralPath $i.path -Name TCPNoDelay -Value ([uint32]$i.tnd) -PropertyType DWord -Force | Out-Null }
      else {
        $current=Get-ItemProperty -LiteralPath $i.path -ErrorAction Stop
        if($null -ne $current.PSObject.Properties['TCPNoDelay']) { Remove-ItemProperty -LiteralPath $i.path -Name TCPNoDelay -ErrorAction Stop }
      }
    }
  }
  if($state.svc){
    foreach($s in $state.svc.PSObject.Properties.Name){
      $entry=$state.svc.$s
      # schema قدیمی فقط رشتهٔ Status داشت؛ schema 2 وضعیت و StartMode را نگه می‌دارد.
      $status=if($entry -is [string]){ $entry }else{ [string]$entry.status }
      $startType=if($entry -is [string]){ '' }else{ [string]$entry.startType }
      if($status -eq 'Running'){
        $service=Get-Service -Name $s -ErrorAction SilentlyContinue
        if($service -and $service.Status -ne 'Running'){
          if($startType -eq 'Disabled'){ Set-Service -Name $s -StartupType Manual -ErrorAction Stop }
          Start-Service -Name $s -ErrorAction Stop
        }
        # اگر سرویس در اصل Disabled ولی موقتاً Running بوده، StartMode را هم برگردان.
        if($startType -eq 'Disabled'){ Set-Service -Name $s -StartupType Disabled -ErrorAction Stop }
      }
    }
  }
  # Keep the recovery file if any essential restoration above throws.
  Remove-Item -LiteralPath $Path -Force -ErrorAction Stop
}
function Apply-Boost {
  $nti=(Get-ItemProperty -LiteralPath $mm -Name NetworkThrottlingIndex -ErrorAction SilentlyContinue).NetworkThrottlingIndex
  $sr =(Get-ItemProperty -LiteralPath $mm -Name SystemResponsiveness -ErrorAction SilentlyContinue).SystemResponsiveness
  $mmProps=Get-ItemProperty -LiteralPath $mm -ErrorAction Stop
  $state=[ordered]@{
    schema=2
    ntiExists=($null -ne $mmProps -and $null -ne $mmProps.PSObject.Properties['NetworkThrottlingIndex'])
    nti=$nti
    srExists=($null -ne $mmProps -and $null -ne $mmProps.PSObject.Properties['SystemResponsiveness'])
    sr=$sr
    ifaces=@()
    svc=[ordered]@{}
  }
  $base='HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces'
  foreach($k in (Get-ChildItem -LiteralPath $base -ErrorAction SilentlyContinue)){
    $p=Get-ItemProperty -LiteralPath $k.PSPath -ErrorAction Stop
    if($p.DhcpIPAddress -or $p.IPAddress){
      $tafProp=$p.PSObject.Properties['TcpAckFrequency']
      $tndProp=$p.PSObject.Properties['TCPNoDelay']
      $state.ifaces+=([ordered]@{
        path=$k.PSPath
        tafExists=($null -ne $tafProp); taf=$(if($null -ne $tafProp){$tafProp.Value}else{$null})
        tndExists=($null -ne $tndProp); tnd=$(if($null -ne $tndProp){$tndProp.Value}else{$null})
      })
    }
  }
  foreach($s in 'wuauserv','BITS','DoSvc'){
    $service=Get-Service -Name $s -ErrorAction SilentlyContinue
    $cim=Get-CimInstance -ClassName Win32_Service -Filter "Name='$s'" -ErrorAction SilentlyContinue
    if($service){
      $mode=if($cim){ [string]$cim.StartMode }else{ '' }
      $state.svc[$s]=[ordered]@{ status=$service.Status.ToString(); startType=$mode }
    }
  }

  # Persist the complete rollback snapshot BEFORE the first registry/service modification.
  $stateDir=Split-Path -Parent $StateFile
  if($stateDir){ [IO.Directory]::CreateDirectory($stateDir) | Out-Null }
  $tmpState="$StateFile.tmp"
  $json=$state | ConvertTo-Json -Depth 8
  [IO.File]::WriteAllText($tmpState,$json,[System.Text.UTF8Encoding]::new($false))
  Move-Item -LiteralPath $tmpState -Destination $StateFile -Force

  Set-RegDword $mmReg 'NetworkThrottlingIndex' ([uint32]::MaxValue)
  Set-RegDword $mmReg 'SystemResponsiveness' '0'
  foreach($i in $state.ifaces){
    New-ItemProperty -LiteralPath $i.path -Name TcpAckFrequency -Value 1 -PropertyType DWord -Force | Out-Null
    New-ItemProperty -LiteralPath $i.path -Name TCPNoDelay -Value 1 -PropertyType DWord -Force | Out-Null
  }
  foreach($s in $state.svc.Keys){
    if($state.svc[$s].status -eq 'Running'){ Stop-Service -Name $s -Force -ErrorAction SilentlyContinue }
  }
}

Revert-Boost
if($RecoverOnly){
  if($LegacyList -and (Test-Path -LiteralPath $LegacyList)){
    $legacyPaths=Get-Content -LiteralPath $LegacyList -Raw | ConvertFrom-Json
    foreach($legacyPath in $legacyPaths){ Revert-Boost -Path ([string]$legacyPath) }
  }
  exit 0
}
try{
  Apply-Boost
  Start-Job -ScriptBlock{ param($extra,$flag)
    $games=@('cs2','csgo','FiveM','FiveM_GTAProcess','FiveM_b2802_GTAProcess','FiveM_b3095_GTAProcess','GTA5','GTA5_Enhanced','PlayGTAV','RDR2','VALORANT-Win64-Shipping','valorant','LeagueClient','LeagueClientUx','dota2','r5apex','r5apex_dx12','ModernWarfare','cod','BlackOps6','TslGame','FortniteClient-Win64-Shipping','RainbowSix','RainbowSixGame','RustClient','Rust','Overwatch','RocketLeague','EscapeFromTarkov','EscapeFromTarkov_BE','destiny2','Cyberpunk2077','eldenring','ffxiv_dx11','Wow','HaloInfinite','DeadByDaylight','DBDGame','ForzaHorizon5','TheFinals','Warframe','bf2042','Warzone','samp','gta_sa','eurotrucks2','WorldOfTanks','minecraft','javaw','bedrock')
    if($extra -ne ''){ $n=[IO.Path]::GetFileNameWithoutExtension($extra); if($n){ $games+=$n } }
    while(-not (Test-Path $flag)){
      Get-Process -Name $games -ErrorAction SilentlyContinue|ForEach-Object{ try{ if($_.PriorityClass -ne 'High'){ $_.PriorityClass='High' } }catch{} }
      Start-Sleep -Seconds 3
    }
  } -ArgumentList $GameExe,$StopFlag|Out-Null
  $p=Start-Process -FilePath $SingBox -ArgumentList @('run','-c',$Cfg) -WindowStyle Hidden -PassThru
  while(-not (Test-Path $StopFlag) -and -not $p.HasExited){ Start-Sleep -Milliseconds 400 }
  if(-not $p.HasExited){ try{$p.Kill()}catch{} }
}
finally{
  Get-Job|Stop-Job -ErrorAction SilentlyContinue
  Get-Job|Remove-Job -Force -ErrorAction SilentlyContinue
  Revert-Boost
  Remove-Item -LiteralPath $StopFlag -Force -ErrorAction SilentlyContinue
}
"#;

fn gameboost_state_file() -> PathBuf { app_data_dir().join("gameboost-state.json") }

// نسخه‌های قبلی state را در TEMP نگه می‌داشتند؛ پیش از ارسال StopFlag یک کپیِ امن
// در AppData می‌گیریم تا اگر wrapper قدیمی هنگامِ خروج state را زود حذف کرد،
// Repair هنوز بتواند مقادیرِ اولیه را بازیابی کند.
fn preserve_legacy_gameboost_states() {
    let legacy_dir = app_data_dir().join("gameboost-legacy");
    if std::fs::create_dir_all(&legacy_dir).is_err() { return; }
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("shabgard_boost_") && name.ends_with(".state.json") {
            let dest = legacy_dir.join(&name);
            if !dest.exists() { let _ = std::fs::copy(entry.path(), dest); }
        }
    }
}

// بازیابیِ تنظیماتِ باقی‌مانده از Game Boost بعد از crash/خاموشی ناگهانی.
// فقط وقتی state واقعاً وجود دارد UAC درخواست می‌شود.
fn restore_gameboost_state() -> Result<bool, String> {
    preserve_legacy_gameboost_states();
    let state = gameboost_state_file();
    let mut legacy_states: Vec<PathBuf> = Vec::new();
    let mut legacy_temp_states: Vec<PathBuf> = Vec::new();
    let legacy_dir = app_data_dir().join("gameboost-legacy");
    let temp_dir = std::env::temp_dir();
    if let Ok(entries) = std::fs::read_dir(&legacy_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("shabgard_boost_") && name.ends_with(".state.json") {
                legacy_states.push(entry.path());
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(&temp_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("shabgard_boost_") && name.ends_with(".state.json") {
                let path = entry.path();
                legacy_temp_states.push(path.clone());
                let file_name = entry.file_name();
                let already_saved = legacy_states.iter().any(|p| p.file_name() == Some(file_name.as_os_str()));
                if !already_saved { legacy_states.push(path); }
                // اگر wrapper قدیمی هنوز زنده است، به آن فرصت بده خودش clean exit کند.
                if let Some(pid) = name.strip_prefix("shabgard_boost_")
                    .and_then(|v| v.strip_suffix(".state.json"))
                    .and_then(|v| v.parse::<u32>().ok()) {
                    if pid != std::process::id() {
                        let _ = std::fs::write(temp_dir.join(format!("shabgard_stop_{pid}.flag")), b"stop");
                    }
                }
            }
        }
    }
    if !state.exists() && legacy_states.is_empty() { return Ok(false); }
    // Give previous wrappers up to 12 seconds to finish their own rollback before this one runs.
    for _ in 0..48 {
        if legacy_temp_states.iter().all(|p| !p.exists()) { break; }
        std::thread::sleep(Duration::from_millis(250));
    }

    let data_dir = app_data_dir();
    let script = data_dir.join("recover-gameboost.ps1");
    let legacy_list = data_dir.join("gameboost-legacy-list.json");
    std::fs::write(&script, GAMEBOOST_PS).map_err(|e| format!("نوشتنِ اسکریپتِ بازیابی نشد: {e}"))?;
    let mut recovery_paths = legacy_states.clone();
    for path in &legacy_temp_states {
        if !recovery_paths.iter().any(|existing| existing == path) {
            recovery_paths.push(path.clone());
        }
    }
    let legacy_strings: Vec<String> = recovery_paths.iter()
        .map(|p| p.to_string_lossy().to_string()).collect();
    std::fs::write(&legacy_list, serde_json::to_vec(&legacy_strings).map_err(|e| e.to_string())?)
        .map_err(|e| format!("نوشتنِ فهرستِ stateهای قدیمی نشد: {e}"))?;
    let params = format!(
        "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\" -StateFile \"{}\" -RecoverOnly -LegacyList \"{}\"",
        script.to_string_lossy(), state.to_string_lossy(), legacy_list.to_string_lossy()
    );
    let Some(h) = spawn_elevated(std::path::Path::new("powershell.exe"), &params) else {
        let _ = std::fs::remove_file(&script);
        let _ = std::fs::remove_file(&legacy_list);
        return Err("دسترسیِ ادمین برای برگرداندنِ تنظیماتِ Game Boost تأیید نشد".into());
    };
    let wait = unsafe { WaitForSingleObject(h as *mut _, 45_000) };
    let mut exit_code = u32::MAX;
    let got_exit_code = wait == 0 && unsafe { GetExitCodeProcess(h as *mut _, &mut exit_code) } != 0;
    unsafe { CloseHandle(h as *mut _); }
    if wait == 0x0000_0102 {
        return Err("بازیابیِ Game Boost بیش از ۴۵ ثانیه طول کشید؛ فایل‌های بازیابی نگه داشته شدند".into());
    }
    if wait != 0 || !got_exit_code || exit_code != 0 {
        return Err(format!("اسکریپتِ بازیابیِ Game Boost کامل نشد (کد: {exit_code})؛ فایل‌های بازیابی نگه داشته شدند"));
    }
    let _ = std::fs::remove_file(&script);
    let _ = std::fs::remove_file(&legacy_list);
    for p in &legacy_temp_states {
        if let Some(pid) = p.file_name().and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("shabgard_boost_"))
            .and_then(|n| n.strip_suffix(".state.json"))
            .and_then(|n| n.parse::<u32>().ok()) {
            let _ = std::fs::remove_file(temp_dir.join(format!("shabgard_stop_{pid}.flag")));
        }
    }
    let legacy_left = recovery_paths.iter().any(|p| p.exists());
    if wait != 0 || state.exists() || legacy_left {
        return Err("حداقل یک فایلِ state باقی مانده؛ بازیابی با موفقیت تأیید نشد".into());
    }
    let _ = std::fs::remove_dir(&legacy_dir);
    log("✅ تنظیماتِ باقی‌ماندهٔ Game Boost به حالتِ قبل برگشت");
    Ok(true)
}

// بستنِ پروسه‌ی کمکی (لایه‌ی Fragment) در مسیرهای خطا
fn drop_child(c: &mut Option<std::process::Child>) {
    if let Some(mut x) = c.take() { let _ = x.kill(); }
}

// رَپِرِ TUNِ ساده (ادمین): sing-box را بالا می‌آورد و موقعِ قطع، اول خودش sing-box را
// می‌بندد، بعد صبر می‌کند آداپتورِ Wintun از ویندوز پاک شود و کشِ DNS را خالی
// می‌کند. چرا: بستنِ اجباریِ sing-box (TerminateProcess) آداپتور/مسیرهای قدیمی را
// چند ثانیه نگه می‌داشت و اینترنتِ سیستم به هم می‌خورد یا اتصالِ بعدی «TUN بالا نیامد»
// می‌داد.
const TUN_WRAPPER_PS: &str = r#"param([string]$SingBox,[string]$Cfg,[string]$StopFlag)
$ErrorActionPreference='SilentlyContinue'
$p=Start-Process -FilePath $SingBox -ArgumentList @('run','-c',$Cfg) -WindowStyle Hidden -PassThru
while(-not (Test-Path $StopFlag) -and -not $p.HasExited){ Start-Sleep -Milliseconds 300 }
if(-not $p.HasExited){ try{$p.Kill()}catch{} }
for($i=0;$i -lt 24;$i++){
  Start-Sleep -Milliseconds 250
  $ad=Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'tun*' -or $_.InterfaceDescription -like '*Wintun*' }
  if(-not $ad){ break }
}
Clear-DnsClientCache
Remove-Item $StopFlag -Force -ErrorAction SilentlyContinue
"#;

// بالا آوردنِ لایه‌ی زنجیره‌ی Fragment در TUN: یک xrayِ سبک و بدونِ ادمین که فقط
// ClientHelloِ اتصال به سرور را تکه‌تکه می‌کند؛ sing-box با socks به آن وصل می‌شود.
// خروجی: (پروسه، فایلِ کانفیگ، پورت). هر خطایی → None (یعنی اتصال بدونِ Fragment).
fn start_frag_chain(link: &str, mux_on: bool) -> Option<(std::process::Child, PathBuf, u16)> {
    let port = free_port();
    let mut xcfg = build_config(link, port, true, false, 0, mux_on, &[])?;
    // در TUN نباید QUIC را بلاک کنیم (برنامه‌ها فالبک ندارند) — قاعده را بر می‌داریم
    if let Some(rs) = xcfg.pointer_mut("/routing/rules").and_then(|r| r.as_array_mut()) {
        rs.retain(|r| !(r["network"] == "udp" && r["port"] == "443"));
    }
    let f = std::env::temp_dir().join(format!("shabgard_chain_{}.json", std::process::id()));
    std::fs::write(&f, serde_json::to_vec(&xcfg).ok()?).ok()?;
    let mut c = Command::new(bin("xray.exe")).arg("run").arg("-c").arg(&f)
        .env("XRAY_LOCATION_ASSET", asset_dir())
        .creation_flags(NOWIN).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped())
        .spawn().ok()?;
    attach_core_log(&mut c);
    adopt(c.id());
    if !port_up(port, 6000) {
        let mut c = c; let _ = c.kill();
        let _ = std::fs::remove_file(&f);
        return None;
    }
    Some((c, f, port))
}

// اسمِ پروسه/فایلِ اجراییِ بازی را پاک‌سازی می‌کند (فقط کاراکترهای امن → جلوی تزریق به PowerShell)
fn sanitize_exe(name: &str) -> Option<String> {
    let n = name.trim();
    if n.is_empty() || n.len() > 80 { return None; }
    if !n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '_' | '-')) { return None; }
    Some(n.to_string())
}

// اتصالِ TUN/گیم — sing-box را با دسترسیِ ادمین بالا می‌آورد (کلِ سیستم از تونل)
// apps: قواعدِ per-app ["chrome.exe:p", "steam.exe:d", "torrent.exe:b"]
pub fn connect_tun(link: &str, game: bool, bypass_iran: bool, boost: bool, game_exe: Option<String>, apps: Vec<String>, fragment: bool, mux_on: bool) -> Result<(), String> {
    disconnect();
    let my_gen = cur_gen();
    // ── Fragment در TUN (زنجیره) ──
    // sing-box (هسته‌ی TUN) معادلِ finalmaskِ Xray را ندارد. پس اگر Fragment روشن باشد
    // و پروتکل را xray بفهمد، یک xrayِ سبک و بدونِ ادمین فقط برای تکه‌تکه‌کردنِ
    // ClientHello جلوی sing-box می‌گذاریم. برای hy2/tuic/wg/anytls معادل ندارد
    // (خودِ این پروتکل‌ها لایه‌ی ضدفیلتر دارند: obfs، پدینگ، دست‌دهی QUIC).
    let chain = fragment && frag_ok_for(link);
    let mut xport: u16 = 0;
    let mut xchild: Option<std::process::Child> = None;
    let mut xcfg_tmp: Option<PathBuf> = None;
    if chain {
        // Fragment «امتیازی» است: هر خطایی در این لایه → بدونِ Fragment و بدونِ گیرکردن
        // وصل می‌شویم (کاربر نباید به‌خاطرِ یک لایه‌ی اضافی از تونل محروم بماند).
        match start_frag_chain(link, mux_on) {
            Some((c, f, p)) => {
                xchild = Some(c); xcfg_tmp = Some(f); xport = p;
                log("Fragment فعال — ClientHello روی اتصالِ سرور تکه‌تکه می‌شود (TUN)");
            }
            None => log("⚠️ لایهٔ Fragment بالا نیامد — بدونِ Fragment وصل می‌شوم"),
        }
    }
    let mut cfg = match build_tun_config_apps(link, game, bypass_iran, &apps, xport) {
        Some(c) => c,
        None => {
            drop_child(&mut xchild);
            if let Some(p) = xcfg_tmp.take() { let _ = std::fs::remove_file(p); }
            log("خطا: کانفیگ برای TUN پشتیبانی نمی‌شود");
            return Err("این کانفیگ برای TUN پشتیبانی نمی‌شود".to_string());
        }
    };
    // آمارِ مصرف/سرعت در TUN: بدونِ clash_api، sing-box هیچ عددی نمی‌دهد و «مصرف»
    // همیشه ۰ می‌ماند (مثلِ hy2 در حالتِ پراکسی).
    let mport = free_port();
    if mport > 0 {
        cfg["experimental"] = json!({ "clash_api": {
            "external_controller": format!("127.0.0.1:{mport}"), "secret": ""
        } });
    }
    let tmp = std::env::temp_dir().join(format!("shabgard_tun_{}.json", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec_pretty(&cfg).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let use_boost = game && boost;
    log(format!("{} به: {}", if game { if use_boost { "🎮 حالتِ گیم + بوست (TUN)" } else { "🎮 حالتِ گیم (TUN)" } } else { "🛡 حالتِ TUN" }, remark_of(link)));
    // اول بدونِ ادمین اعتبارسنجی کن تا اگر کانفیگ خراب است بی‌خود UAC نپرسیم
    if let Ok(out) = Command::new(bin("sing-box.exe")).arg("check").arg("-c").arg(&tmp)
        .creation_flags(NOWIN).output()
    {
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let last = err.lines().last().unwrap_or("").to_string();
            log(format!("کانفیگِ TUN نامعتبر: {}", last));
            let _ = std::fs::remove_file(&tmp);
            drop_child(&mut xchild);
            if let Some(p) = xcfg_tmp.take() { let _ = std::fs::remove_file(p); }
            return Err(format!("کانفیگِ TUN نامعتبر: {last}"));
        }
    }
    let pid = std::process::id();
    let (h, stop_flag) = if use_boost {
        // گیم‌بوست: یک رَپرِ PowerShell (ادمین) که تویک‌ها را می‌زند، sing-box را اجرا می‌کند و
        // موقعِ دیدنِ فایلِ StopFlag همه‌چیز را برمی‌گرداند (پس با یک UAC هم بوست هم تونل).
        let ps = std::env::temp_dir().join(format!("shabgard_boost_{pid}.ps1"));
        let flag = std::env::temp_dir().join(format!("shabgard_stop_{pid}.flag"));
        let state = gameboost_state_file();
        let _ = std::fs::remove_file(&flag);
        std::fs::write(&ps, GAMEBOOST_PS).map_err(|e| e.to_string())?;
        let sb = bin("sing-box.exe");
        let exe_arg = game_exe.and_then(|g| sanitize_exe(&g)).unwrap_or_default();
        let params = format!(
            "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\" -Cfg \"{}\" -SingBox \"{}\" -StopFlag \"{}\" -StateFile \"{}\" -GameExe \"{}\"",
            ps.to_string_lossy(), tmp.to_string_lossy(), sb.to_string_lossy(),
            flag.to_string_lossy(), state.to_string_lossy(), exe_arg
        );
        let Some(h) = spawn_elevated(std::path::Path::new("powershell.exe"), &params) else {
            let _ = std::fs::remove_file(&tmp);          // کانفیگِ موقت جا نماند
            drop_child(&mut xchild);
            if let Some(p) = xcfg_tmp.take() { let _ = std::fs::remove_file(p); }
            log("گیم لغو شد (دسترسیِ ادمین رد شد)");
            return Err("برای گیم‌مود باید «Yes» را در پنجره‌ی ادمین (UAC) بزنی".to_string());
        };
        (h, Some(flag))
    } else {
        // TUNِ ساده هم از داخلِ رَپِر بالا می‌آید تا وقتِ قطع، تمیز بسته شود (پایین را ببین)
        let ps = std::env::temp_dir().join(format!("shabgard_tun_{pid}.ps1"));
        let flag = std::env::temp_dir().join(format!("shabgard_tunstop_{pid}.flag"));
        let _ = std::fs::remove_file(&flag);
        std::fs::write(&ps, TUN_WRAPPER_PS).map_err(|e| e.to_string())?;
        let sb = bin("sing-box.exe");
        let params = format!(
            "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\" -SingBox \"{}\" -Cfg \"{}\" -StopFlag \"{}\"",
            ps.to_string_lossy(), sb.to_string_lossy(), tmp.to_string_lossy(), flag.to_string_lossy()
        );
        let Some(h) = spawn_elevated(std::path::Path::new("powershell.exe"), &params) else {
            let _ = std::fs::remove_file(&tmp);          // کانفیگِ موقت جا نماند
            drop_child(&mut xchild);
            if let Some(p) = xcfg_tmp.take() { let _ = std::fs::remove_file(p); }
            log("TUN لغو شد (دسترسیِ ادمین رد شد)");
            return Err("برای TUN باید «Yes» را در پنجره‌ی ادمین (UAC) بزنی".to_string());
        };
        (h, Some(flag))
    };
    // اگر پروسه در چند ثانیه بمیرد یعنی درایورِ WinTun نیست یا سرور مرده است
    std::thread::sleep(Duration::from_millis(2800));
    if !handle_alive(h) {
        stop_tun(h, &stop_flag);
        let _ = std::fs::remove_file(&tmp);
        drop_child(&mut xchild);
        if let Some(p) = xcfg_tmp.take() { let _ = std::fs::remove_file(p); }
        log("خطا: TUN بالا نیامد (درایور/کانفیگ/سرور)");
        return Err("TUN بالا نیامد — درایورِ WinTun یا کانفیگ/سرور مشکل دارد".into());
    }
    // تأییدِ واقعیِ اتصال (کلِ سیستم از تونل می‌رود، پس درخواستِ مستقیم هم از تونل خارج می‌شود).
    // چند تلاش می‌دهیم چون بالا آمدنِ کاملِ تونل کمی طول می‌کشد. اگر جواب نداد، «متصل» نگو.
    let mut ok = false;
    for _ in 0..3 {
        if cur_gen() != my_gen { stop_tun(h, &stop_flag); let _ = std::fs::remove_file(&tmp); drop_child(&mut xchild); return Err("کنسل شد".into()); }
        if probe_direct() && probe_volume(None) { ok = true; break; }
        std::thread::sleep(Duration::from_millis(1200));
    }
    if cur_gen() != my_gen { stop_tun(h, &stop_flag); let _ = std::fs::remove_file(&tmp); drop_child(&mut xchild); return Err("کنسل شد".into()); }
    if !ok {
        stop_tun(h, &stop_flag);
        let _ = std::fs::remove_file(&tmp);
        drop_child(&mut xchild);
        if let Some(p) = xcfg_tmp.take() { let _ = std::fs::remove_file(p); }
        log("خطا: تونل بالا آمد ولی ترافیک رد نشد (سرور مرده) — «متصل» نشد");
        return Err("این سرور از تونل جواب نداد — یکی دیگر را امتحان کن".into());
    }
    let wgen = {
        let mut g = eng().lock().unwrap();
        g.gen += 1;
        g.sb = Some(h); g.stop = stop_flag; g.connected = true; g.link = Some(link.to_string()); g.cfg = Some(tmp);
        g.port = 0; g.mport = mport;
        g.child = xchild.take();   // لایه‌ی Fragment (اگر روشن است) — با disconnect بسته می‌شود
        if let Some(p) = xcfg_tmp.take() { g.chain_cfg = Some(p); }
        // Fragment فقط اگر زنجیره واقعاً بالا آمده باشد؛ Mux هم فقط روی همان لایه معنا دارد
        g.frag_active = xport > 0;
        g.mux_active = xport > 0 && mux_on && !link.to_lowercase().contains("flow=xtls-rprx-vision");
        g.gen
    };
    std::thread::spawn(move || watchdog(wgen)); // پایشِ افتادنِ تونل (قبلاً فقط برای xray بود)
    log(if use_boost { "✅ گیم متصل شد — بوستِ شبکه فعال، همه‌ی ترافیک از تونل" } else { "✅ TUN متصل شد — همه‌ی ترافیک (بازی/برنامه‌ها) از تونل می‌رود" });
    Ok(())
}

// توقفِ تونل/گیم: در حالتِ گیم‌بوست اول StopFlag را می‌سازیم تا رَپر تنظیماتِ سیستم را
// تمیز برگرداند و خودش ببندد؛ بعد هندل را می‌بندیم. TUNِ ساده هم رَپِر دارد (تمیز می‌بندد).
fn stop_tun(h: isize, stop_flag: &Option<PathBuf>) {
    if let Some(flag) = stop_flag {
        let _ = std::fs::write(flag, b"stop");
        // تا ۱۲ ثانیه فرصت بده رَپر revert کند و خودش خارج شود
        for _ in 0..48 { if !handle_alive(h) { break; } std::thread::sleep(Duration::from_millis(250)); }
    } else {
        std::thread::sleep(Duration::from_millis(300));
    }
    kill_handle(h);
}

// ==========================================================================
//   رله (بلک‌اوت) — تونل از مسیرِ گوگل + کلادفلر برای وقتی اینترنت تقریباً قطع است
//   relay.exe یک پراکسیِ محلی روی ۸۰۸۵ بالا می‌آورد که ترافیک را با domain-fronting
//   از IP گوگل به Google Apps Script و از آنجا به Workerِ خودِ کاربر می‌فرستد.
//   نکته: رله MITM می‌کند، پس یک گواهیِ ریشه لازم دارد. مسیرِ CA را *ثابت* می‌دهیم
//   (DFT_CA_DIR) وگرنه زیرِ PyInstaller هر اجرا یک CA جدید ساخته و نصب می‌شد.
// ==========================================================================
const RELAY_PORT: u16 = 8085;

// ── پورتابل: اگر کنارِ exe پوشهٔ «data» باشد (یا فایلِ portable.txt)، همهٔ داده‌ها
// همان‌جا می‌روند — نه AppData، نه رجیستری. حذفِ پوشه = حذفِ کامل.
// در حالتِ نصب‌شده مثل قبل %LOCALAPPDATA%\Shabgard استفاده می‌شود.
pub fn portable_root() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    // فایلِ نشانگر — حتی اگر کاربر پوشهٔ data را نداشته باشد، ساختنش پورتابل می‌کند
    if exe_dir.join("portable.txt").exists() {
        return Some(exe_dir);
    }
    None
}

pub fn app_data_dir() -> PathBuf {
    if let Some(root) = portable_root() {
        let d = root.join("data");
        let _ = std::fs::create_dir_all(&d);
        return d;
    }
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let d = PathBuf::from(base).join("Shabgard");  // مسیرِ لاتین: امن‌تر برای ابزارهای بیرونی
    let _ = std::fs::create_dir_all(&d);
    d
}

// auth_key و script_idها از ویزاردِ بلک‌اوت می‌آیند (آدرسِ Worker داخلِ خودِ Code.gs است)
pub fn connect_relay(auth_key: &str, script_ids: Vec<String>) -> Result<(), String> {
    if auth_key.trim().is_empty() { return Err("کلیدِ رله خالی است (مرحله ۱)".into()); }
    let ids: Vec<String> = script_ids.into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .collect();
    if ids.is_empty() { return Err("Script ID معتبر نیست (مرحله ۳)".into()); }

    disconnect();
    let my_gen = cur_gen();
    log(format!("🌙 در حال اتصالِ رله ({} اسکریپت)…", ids.len()));

    let dir = app_data_dir();
    let ca_dir = dir.join("relay-ca");
    let _ = std::fs::create_dir_all(&ca_dir);
    let cfg_path = dir.join("relay-config.json");
    let cfg = json!({
        "mode": "apps_script",
        "front_domain": "www.google.com",
        "auth_key": auth_key.trim(),
        "script_ids": ids,
        "listen_host": "127.0.0.1",
        "listen_port": RELAY_PORT,
        "socks5_enabled": false,
        "log_level": "WARNING",
        "lan_sharing": false,
        // با چند اکانت، هر درخواست را فقط به یک اکانت بفرست تا سهمِ روزانه تقسیم شود
        // (parallel_relay=2 هر درخواست را به هر دو اکانت می‌فرستد و مصرفِ هر دو را دو برابر می‌کند)
        "parallel_relay": if ids.len() > 1 { 1 } else { 2 },
        "relay_timeout": 25,
        "tls_connect_timeout": 15,
        "tcp_connect_timeout": 10
    });
    std::fs::write(&cfg_path, serde_json::to_vec_pretty(&cfg).map_err(|e| e.to_string())?)
        .map_err(|e| format!("نوشتنِ کانفیگِ رله نشد: {e}"))?;

    // اگر پورت از اجرای قبلی اشغال است، همان‌جا رد شو (پروسه‌ی دیگری را نمی‌کُشیم)
    if TcpStream::connect_timeout(&format!("127.0.0.1:{RELAY_PORT}").parse().unwrap(),
                                  Duration::from_millis(300)).is_ok() {
        log("پورتِ ۸۰۸۵ اشغال است — احتمالاً رله از قبل بالاست");
    }

    let child = Command::new(bin("relay.exe"))
        .arg("-c").arg(&cfg_path)
        .env("DFT_CA_DIR", &ca_dir)   // CAِ ثابت: فقط یک گواهی، برای همیشه
        .creation_flags(NOWIN)
        .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
        .spawn().map_err(|e| { log("خطا: اجرای رله نشد"); format!("اجرای رله نشد: {e}") })?;
    adopt(child.id());

    // رله کندتر از xray بالا می‌آید (ساختِ CA + اسکنِ IP گوگل)
    if !port_up(RELAY_PORT, 25000) || cur_gen() != my_gen {
        let mut c = child; let _ = c.kill();
        if cur_gen() != my_gen { return Err("کنسل شد".into()); }
        log("خطا: رله بالا نیامد — کلید/Script ID یا Worker را چک کن");
        return Err("رله بالا نیامد — کلید، Script ID و Worker را چک کن".into());
    }
    // تأییدِ واقعی: قبل از دست‌زدن به پراکسیِ سیستم مطمئن شو ترافیک رد می‌شود
    let ok = probe_proxy(RELAY_PORT);
    if cur_gen() != my_gen { let mut c = child; let _ = c.kill(); return Err("کنسل شد".into()); }
    if !ok {
        let mut c = child; let _ = c.kill();
        log("خطا: رله جواب نداد (GAS/Worker مشکل دارد)");
        return Err("رله جواب نداد — مراحلِ ویزارد (Deploy و دسترسیِ Anyone) را چک کن".into());
    }
    if !set_proxy(&format!("127.0.0.1:{RELAY_PORT}")) {
        let mut c = child; let _ = c.kill(); let _ = c.wait();
        let _ = std::fs::remove_file(&cfg_path);
        return Err("ویندوز نتوانست پراکسیِ شبگرد را فعال کند؛ وضعیتِ قبلی بازیابی شد".into());
    }
    let gen = {
        let mut g = eng().lock().unwrap();
        g.gen += 1;
        g.child = Some(child); g.exe = Some(bin("relay.exe"));
        g.connected = true; g.link = Some("__relay__".into());
        g.cfg = Some(cfg_path);       // تا Kill Switch بتواند رله را دوباره بالا بیاورد
        g.port = RELAY_PORT;
        g.gen
    };
    std::thread::spawn(move || watchdog(gen));
    log("✅ رله وصل شد (پراکسیِ سیستم روی ۸۰۸۵)");
    Ok(())
}

// ---------- پراکسیِ سیستم ----------
#[link(name = "wininet")]
extern "system" {
    fn InternetSetOptionW(h: *mut core::ffi::c_void, opt: u32, buf: *mut core::ffi::c_void, len: u32) -> i32;
}
fn refresh_inet() { unsafe { InternetSetOptionW(std::ptr::null_mut(), 39, std::ptr::null_mut(), 0); InternetSetOptionW(std::ptr::null_mut(), 37, std::ptr::null_mut(), 0); } }
fn reg(args: &[&str]) { let _ = Command::new("reg").args(args).creation_flags(NOWIN).output(); }
fn reg_checked(args: &[&str]) -> bool {
    Command::new("reg").args(args).creation_flags(NOWIN).output()
        .map(|out| out.status.success()).unwrap_or(false)
}
const IKEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings";

fn reg_query(val: &str) -> String {
    if let Ok(out) = Command::new("reg").args(["query", IKEY, "/v", val]).creation_flags(NOWIN).output() {
        let s = String::from_utf8_lossy(&out.stdout);
        for line in s.lines() {
            let t = line.trim_start();
            if t.starts_with(val) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 { return parts[2..].join(" "); }
            }
        }
    }
    String::new()
}
// پراکسیِ قبلی (مثلِ v2rayN/nekobox) را نگه می‌داریم تا موقعِ قطع برگردانیم — هرگز آن را خراب نکن.
// سه بخش: (فعال، آدرس، لیستِ استثناها) — قبلاً ProxyOverride ذخیره نمی‌شد و لیستِ
// استثناهای کاربر برای همیشه با «localhost;127.*;<local>» عوض می‌شد.
fn prev() -> &'static Mutex<Option<(String, String, String)>> {
    static P: OnceLock<Mutex<Option<(String, String, String)>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(None))
}
// پراکسیِ قبلی را روی دیسک هم نگه می‌داریم. اگر اپ کرش کند یا با Task Manager بسته
// شود، حافظه از بین می‌رود و پراکسیِ سیستم روی پورتِ مرده گیر می‌کند → کاربر کلاً
// بی‌اینترنت می‌شود. با این فایل، اجرای بعدی خودش وضعیت را برمی‌گرداند.
fn prev_file() -> PathBuf { app_data_dir().join("prev-proxy.json") }
// پراکسیِ اصلیِ کاربر (v2rayN و…) — پشتیبانِ پایدار (هرگز خودکار پاک نمی‌شود)
// تا اگر mid-session state از بین رفت یا اپ کرش کرد، همچنان بتوانیم برگردانیم.
fn user_proxy_file() -> PathBuf { app_data_dir().join("user-proxy.json") }
// مالکیتِ پراکسیِ فعال: اگر کاربر در میانهٔ جلسه پراکسی را عوض کند، هنگامِ قطع
// نباید snapshot قدیمی را روی تنظیمِ جدیدش بنویسیم.
fn active_proxy_file() -> PathBuf { app_data_dir().join("active-proxy.json") }
fn write_active_proxy(hp: &str) {
    let payload = serde_json::to_vec(&json!({
        "enable": true,
        "server": hp,
        "override": "localhost;127.*;<local>"
    })).unwrap_or_default();
    let _ = std::fs::write(active_proxy_file(), payload);
}
fn active_proxy_matches_current() -> bool {
    let Ok(txt) = std::fs::read_to_string(active_proxy_file()) else { return false };
    let Ok(j) = serde_json::from_str::<Value>(&txt) else { return false };
    let Some(server) = j["server"].as_str() else { return false };
    let Some(override_list) = j["override"].as_str() else { return false };
    let current_enable = proxy_enabled(&reg_query("ProxyEnable"));
    let current_server = reg_query("ProxyServer");
    let current_override = reg_query("ProxyOverride");
    j["enable"].as_bool() == Some(current_enable)
        && server == current_server.as_str()
        && override_list == current_override.as_str()
}
fn clear_active_proxy_marker() { let _ = std::fs::remove_file(active_proxy_file()); }

fn set_proxy(hp: &str) -> bool {
    let en = reg_query("ProxyEnable");
    let sv = reg_query("ProxyServer");
    let ov = reg_query("ProxyOverride");
    // فقط اگر پراکسیِ فعلی یک پراکسیِ واقعیِ کاربر است (نه یک پورتِ محلیِ مردهٔ
    // بازماندهٔ خودِ Shabgard) آن را به‌عنوانِ «قبلی» ذخیره کن. وگرنه فایلِ قبلی
    // (که پراکسیِ واقعیِ کاربر را دارد) دست‌نخورده می‌ماند.
    let current_is_leftover = sv.strip_prefix("127.0.0.1:")
        .and_then(|p| p.parse::<u16>().ok())
        .map(|p| {
            let dead = TcpStream::connect_timeout(
                &format!("127.0.0.1:{p}").parse().unwrap(),
                Duration::from_millis(400),
            ).is_err();
            dead && (active_proxy_matches_current() || legacy_shabgard_proxy_config(p))
        })
        .unwrap_or(false);
    if !current_is_leftover {
        let payload = serde_json::to_vec(&json!({ "enable": en, "server": sv, "override": ov })).unwrap_or_default();
        let _ = std::fs::write(&prev_file(), &payload);
        *prev().lock().unwrap() = Some((en.clone(), sv.clone(), ov.clone()));
        // پشتیبانِ پایدار: فقط اگر پراکسیِ واقعیِ غیرخالی است ذخیره کن (نه حالتِ خاموش)
        let is_real_proxy = !sv.is_empty() && (!sv.starts_with("127.0.0.1:") ||
            sv.rsplit(':').next().and_then(|p| p.parse::<u16>().ok())
                .map(|p| TcpStream::connect_timeout(&format!("127.0.0.1:{p}").parse().unwrap(), Duration::from_millis(400)).is_ok())
                .unwrap_or(false));
        if is_real_proxy {
            let _ = std::fs::write(&user_proxy_file(), &payload);
        }
    } else if let Some(saved) = saved_proxy_state() {
        // اجرایِ تازه بعد از crash: پراکسیِ قبلی یک loopback مرده است؛ snapshot
        // قبلی را در حافظه هم نگه دار تا قطعِ همین اتصال آن را دقیق برگرداند.
        *prev().lock().unwrap() = Some(saved);
    } else {
        // پورتِ مرده با marker/config خودِ Shabgard شناسایی شده، اما backup نداریم.
        // در این حالت پراکسی را هنگام قطع خاموش کن؛ loopback مرده نباید بماند.
        *prev().lock().unwrap() = Some(("0".to_string(), String::new(), String::new()));
        log("⚠️ backup پراکسی پیدا نشد؛ پراکسیِ محلیِ مرده پس از قطع خاموش می‌شود");
    }
    reg(&["add", IKEY, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", "1", "/f"]);
    reg(&["add", IKEY, "/v", "ProxyServer", "/d", hp, "/f"]);
    reg(&["add", IKEY, "/v", "ProxyOverride", "/d", "localhost;127.*;<local>", "/f"]);
    refresh_inet();
    // Marker را فقط بعد از تأییدِ هر سه مقدار بنویس؛ اگر ثبتِ پراکسی در ویندوز
    // ناقص ماند، snapshot حافظه هنوز برای برگرداندنِ وضعیت قبلی موجود است.
    if proxy_enabled(&reg_query("ProxyEnable"))
        && reg_query("ProxyServer") == hp
        && reg_query("ProxyOverride") == "localhost;127.*;<local>" {
        write_active_proxy(hp);
        log(format!("پراکسیِ سیستم ست شد: {}", hp));
        true
    } else {
        clear_active_proxy_marker();
        log("⚠️ ویندوز همهٔ مقادیرِ پراکسی را نپذیرفت؛ در حالِ برگرداندنِ وضعیتِ قبلی هستم");
        // اگر نوشتنِ رجیستری نصفه انجام شد، تا جای ممکن همان لحظه rollback کن.
        // در صورتِ شکست snapshot در حافظه و روی دیسک باقی می‌ماند تا Repair دوباره تلاش کند.
        let saved = prev().lock().unwrap().clone();
        if let Some(state) = saved {
            if apply_proxy_state(&state) {
                prev().lock().unwrap().take();
                log("وضعیتِ قبلیِ پراکسی پس از خطای ثبت بازیابی شد");
            } else {
                log("⚠️ rollback خودکارِ پراکسی کامل نشد؛ snapshot برای Repair نگه داشته شد");
            }
        }
        false
    }
}
fn proxy_enabled(value: &str) -> bool {
    matches!(value.trim().split_whitespace().next(), Some("0x1") | Some("1"))
}

fn read_proxy_state(path: &PathBuf) -> Option<(String, String, String)> {
    let txt = std::fs::read_to_string(path).ok()?;
    let j = serde_json::from_str::<Value>(&txt).ok()?;
    let obj = j.as_object()?;
    let enable = obj.get("enable")?.as_str()?.to_string();
    Some((
        enable,
        obj.get("server").and_then(Value::as_str).unwrap_or("").to_string(),
        obj.get("override").and_then(Value::as_str).unwrap_or("").to_string(),
    ))
}

fn saved_proxy_state() -> Option<(String, String, String)> {
    // prev-proxy متعلق به آخرین session است و حتی اگر خالی/غیرفعال باشد authoritative است.
    // user-proxy فقط fallback برای وقتی است که فایلِ session وجود ندارد یا خراب شده.
    read_proxy_state(&prev_file()).or_else(|| read_proxy_state(&user_proxy_file()))
}

fn apply_proxy_state(state: &(String, String, String)) -> bool {
    let (en, sv, ov) = state;
    let mut ok = true;
    if sv.is_empty() {
        if !reg_query("ProxyServer").is_empty() {
            ok &= reg_checked(&["delete", IKEY, "/v", "ProxyServer", "/f"]);
        }
    } else {
        ok &= reg_checked(&["add", IKEY, "/v", "ProxyServer", "/t", "REG_SZ", "/d", sv, "/f"]);
    }
    if ov.is_empty() {
        if !reg_query("ProxyOverride").is_empty() {
            ok &= reg_checked(&["delete", IKEY, "/v", "ProxyOverride", "/f"]);
        }
    } else {
        ok &= reg_checked(&["add", IKEY, "/v", "ProxyOverride", "/t", "REG_SZ", "/d", ov, "/f"]);
    }
    ok &= reg_checked(&["add", IKEY, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", if proxy_enabled(en) { "1" } else { "0" }, "/f"]);
    if !ok { return false; }
    refresh_inet();
    let actual_server = reg_query("ProxyServer");
    let actual_override = reg_query("ProxyOverride");
    let server_ok = if sv.is_empty() { actual_server.is_empty() } else { actual_server.as_str() == sv.as_str() };
    let override_ok = if ov.is_empty() { actual_override.is_empty() } else { actual_override.as_str() == ov.as_str() };
    proxy_enabled(&reg_query("ProxyEnable")) == proxy_enabled(en) && server_ok && override_ok
}

fn unset_proxy() {
    // اگر کاربر بعد از اتصال، پراکسی یا استثناها را دستی عوض کرده باشد، snapshot
    // شبگرد نباید تنظیمِ جدید را overwrite کند.
    if active_proxy_file().exists() && !active_proxy_matches_current() {
        prev().lock().unwrap().take();
        clear_active_proxy_marker();
        refresh_inet();
        log("پراکسیِ فعلی با پراکسیِ شبگرد فرق دارد؛ تنظیمِ جدیدِ کاربر دست‌نخورده ماند");
        return;
    }
    // Snapshot حافظه فقط متعلق به پراکسی‌ای است که همین اجرای شبگرد تغییر داده است.
    if let Some(state) = prev().lock().unwrap().take() {
        if apply_proxy_state(&state) {
            clear_active_proxy_marker();
            log(if proxy_enabled(&state.0) && !state.1.is_empty() {
                "پراکسیِ قبلی برگردانده شد"
            } else {
                "وضعیتِ قبلیِ پراکسی (خاموش/بدون سرور) برگردانده شد"
            });
        } else {
            log("⚠️ ویندوز اجازهٔ بازیابیِ کاملِ پراکسی را نداد؛ marker برای تلاشِ بعدی نگه داشته شد");
        }
        return;
    }

    // بدون markerِ مالکیت، نمی‌توان فهمیدِ loopback متعلق به شبگرد است یا
    // ابزار دیگری؛ بنابراین هیچ backup قدیمی را روی پراکسیِ فعلی اعمال نکن.
    refresh_inet();
}

// پشتیبانیِ مهاجرت از نسخه‌های قبلی که markerِ مالکیت نداشتند:
// فقط وقتی فایلِ کانفیگِ موقتِ خودِ شبگرد دقیقاً همین پورت را نشان دهد، پراکسیِ مرده را legacy می‌دانیم.
fn legacy_shabgard_proxy_config(port: u16) -> bool {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return false };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("shabgard_") || !name.ends_with(".json")
            || name.starts_with("shabgard_tun_") || name.starts_with("shabgard_chain_")
            || name.starts_with("shabgard_test_") || name.starts_with("shabgard_sb_test_") { continue; }
        let Ok(bytes) = std::fs::read(entry.path()) else { continue };
        let Ok(cfg) = serde_json::from_slice::<Value>(&bytes) else { continue };
        if cfg["inbounds"].as_array().map(|ins| ins.iter().any(|inb|
            inb["port"].as_u64() == Some(port as u64)
                || inb["listen_port"].as_u64() == Some(port as u64)
        )).unwrap_or(false) { return true; }
    }
    false
}

// اگر اجرای قبلی کرش کرد و پراکسی را روی پورتِ مرده رها کرد، آن را به snapshot قبلی برگردان.
fn restore_proxy_if_stale() -> bool {
    // marker برای نسخه‌های جدید؛ هر loopback دیگری ممکن است متعلق به v2rayN یا ابزار دیگر باشد.
    let has_marker = active_proxy_file().exists();
    if has_marker && !active_proxy_matches_current() {
        clear_active_proxy_marker();
        return true;
    }
    let cur = reg_query("ProxyServer");
    let cur_on = proxy_enabled(&reg_query("ProxyEnable"));
    let port = cur.strip_prefix("127.0.0.1:").and_then(|p| p.parse::<u16>().ok());
    let dead_local = cur_on && port.map(|p|
        TcpStream::connect_timeout(&format!("127.0.0.1:{p}").parse().unwrap(),
                                   Duration::from_millis(400)).is_err()
    ).unwrap_or(false);
    if !dead_local { return true; }
    // بدون marker فقط فایلِ config باقی‌مانده از نسخه‌های قدیمی اجازهٔ بازیابی می‌دهد.
    if !has_marker && !port.map(legacy_shabgard_proxy_config).unwrap_or(false) { return true; }
    if let Some(saved) = saved_proxy_state() {
        if !apply_proxy_state(&saved) {
            log("⚠️ بازیابیِ پراکسی شکست خورد؛ marker برای تلاشِ بعدی نگه داشته شد");
            return false;
        }
        clear_active_proxy_marker();
        log("پراکسی و استثناهای قبلی بعد از بسته‌شدنِ ناگهانی برگردانده شد");
        return true;
    }
    // هیچ snapshotی نیست → فقط loopback مرده را خاموش کن.
    if !reg_checked(&["add", IKEY, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", "0", "/f"]) {
        log("⚠️ خاموش‌کردنِ پراکسیِ محلیِ مرده در رجیستری شکست خورد");
        return false;
    }
    refresh_inet();
    clear_active_proxy_marker();
    log("پراکسیِ محلیِ مردهٔ بازمانده خاموش شد (اینترنت آزاد شد)");
    true
}

// ---------- اتصال / قطع ----------
// carrier: برای wg:// روی نت‌هایی که UDP بسته است (تونل داخلِ تونل)
pub fn connect_via(link: &str, fragment: bool, bypass_iran: bool, carrier: Option<String>, mux: bool, apps: Vec<String>) -> Result<(), String> {
    // تنظیماتِ همین اتصال را نگه دار — failover با همین‌ها به سرورِ بعدی می‌رود
    *last_opts().lock().unwrap() = (fragment, bypass_iran, mux, apps.clone());
    // stderrِ هستهٔ این اتصال را از صفر بنویس تا علتِ خطای همین تست واضح باشد
    let _ = std::fs::remove_file(app_data_dir().join("core.err.log"));
    log(format!("── اتصالِ تازه · fragment={fragment} bypass={bypass_iran} mux={mux} ──"));
    disconnect();
    let my_gen = cur_gen();   // اگر کاربر کنسل بزند، این کهنه می‌شود و ما برمی‌گردیم
    // hy2/tuic (QUIC/UDP) را xray نمی‌فهمد → با sing-box به‌عنوانِ پراکسیِ محلی (بدونِ ادمین) بالا می‌آوریم
    let is_wg = is_wireguard(link);
    let singbox_only = needs_singbox(link);
    if link_wants_insecure(link) {
        log("⚠️ این لینک درخواستِ خاموش‌کردنِ بررسیِ گواهی TLS دارد؛ برای امنیت نادیده گرفته شد. سرور باید گواهی معتبر داشته باشد.");
    }
    // در لاگ بنویس چه بهینه‌سازی‌هایی فعال است (برای اینکه کاربر مطمئن شود واقعاً اعمال شده)
    // mux فقط اگر کاربر خواسته باشد؛ و نه در Vision (Xray اجازه نمی‌دهد) و نه در sing-box-only
    let mux_on = mux && !singbox_only && !link.to_lowercase().contains("flow=xtls-rprx-vision");
    // Fragment فقط وقتی معنا دارد که اتصال به سرور TLS/TCP باشد و هسته xray باشد
    let mut frag_on = fragment && !singbox_only && frag_ok_for(link);
    // حافظهٔ خودِ کانفیگ: اگر تازگی همین کانفیگ با Fragment دست‌دهی نشده، دوباره
    // امتحانش نکن — کاربر نباید به‌خاطرِ یک دکمه «قطع» ببیند.
    if frag_on && caps::frag_known_bad(link) {
        log("این کانفیگ قبلاً با Fragment وصل نشد — بدونِ Fragment امتحان می‌کنم");
        frag_on = false;
    }
    if fragment && !frag_on {
        log("Fragment روی این کانفیگ پشتیبانی نمی‌شود — بدونِ Fragment وصل می‌شوم");
    }
    log(format!("در حال اتصال به: {}{}{}{}", remark_of(link),
        if frag_on { " · Fragment" } else { "" },
        if mux_on { " · Mux" } else { "" },
        if bypass_iran { " · بایپسِ ایران" } else { "" }));
    let (port, mport) = free_ports();   // پورتِ پراکسی + پورتِ آمارِ مصرفِ داده
    let _ = std::fs::remove_file(access_log_path());   // هر اتصال، فعالیتِ تازه
    let exe = if singbox_only { bin("sing-box.exe") } else { bin("xray.exe") };
    // بالا آوردنِ هسته به‌صورتِ تابع تا اگر Fragment اتصال را شکست، یک‌بار بدونِ آن
    // تلاش شود (کاربر نباید به‌خاطرِ دکمهٔ DPI از سرورِ سالم محروم شود).
    let spawn_core = |frag: bool| -> Result<(Child, PathBuf), String> {
        let cfg = if is_wg {
            build_wg_config_via(link, port, carrier.as_deref(), &apps)
        } else if singbox_only {
            build_singbox_proxy_config(link, port, mport, &apps)
        } else {
            build_config(link, port, frag, bypass_iran, mport, mux_on, &apps)
        }.ok_or_else(|| "این کانفیگ پشتیبانی نمی‌شود".to_string())?;
        let tmp = std::env::temp_dir().join(format!("shabgard_{}.json", std::process::id()));
        std::fs::write(&tmp, serde_json::to_vec(&cfg).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let mut child = Command::new(&exe).arg("run").arg("-c").arg(&tmp)
            .env("XRAY_LOCATION_ASSET", asset_dir())
            // خروجیِ xray به‌طورِ پیش‌فرض روی stdout است؛ قبلاً null می‌شد و core.err.log
            // همیشه خالی می‌ماند → هیچ سرنخی از علتِ شکست نداشتیم.
            .creation_flags(NOWIN).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped())
            .spawn().map_err(|e| format!("اجرای هسته نشد: {e}"))?;
        attach_core_log(&mut child);
        adopt(child.id());
        if !port_up(port, 6000) || cur_gen() != my_gen {
            let mut c = child; let _ = c.kill();
            let _ = std::fs::remove_file(&tmp);
            return Err(if cur_gen() != my_gen { "کنسل شد".to_string() }
                       else { "اتصال برقرار نشد (کانفیگ/نت)".to_string() });
        }
        Ok((child, tmp))
    };
    if !apps.is_empty() {
        // در پراکسیِ سیستم هسته نامِ برنامه را نمی‌بیند (نه ادمین) → قاعده اعمال نمی‌شود؛
        // برای per-app واقعی باید حالتِ TUN روشن باشد. لاگ باید همین را بگوید، نه خلافش.
        log(format!("حالتِ پراکسی: {} قاعدهٔ per-app نادیده گرفته شد (فقط در TUN کار می‌کند)", apps.len()));
    }
    let mut frag_used = frag_on;
    let (child, tmp) = match spawn_core(frag_on) {
        Ok(v) => v,
        Err(e) if frag_on && e != "کنسل شد" && cur_gen() == my_gen => {
            log("⚠️ با Fragment وصل نشد — بدونِ Fragment دوباره تلاش می‌کنم");
            frag_used = false;
            let v = spawn_core(false).map_err(|e2| { log(format!("خطا: {e2}")); e2 });
            match v { Ok(v) => v, Err(e2) => return Err(e2) }
        }
        Err(e) => { log(format!("خطا: {e}")); return Err(e); }
    };
    if cur_gen() != my_gen {
        let mut c = child; let _ = c.kill();
        return Err("کنسل شد".into());
    }
    // مثلِ v2rayN: به‌محضِ بالا آمدنِ پراکسیِ محلی وصل اعلام می‌شود و پراکسیِ سیستم
    // تنظیم می‌شود (≈۰٫۳–۰٫۶ ثانیه). تستِ واقعی و بررسیِ «از ایران خارج شد؟» در
    // پس‌زمینه انجام می‌شود؛ اگر سرور مرده بود همان‌جا با پیامِ روشن قطع می‌شود.
    // آخرین ایستگاه: اگر کاربر همین حالا «کنسل» زد، نباید پراکسی را عوض کنیم و
    // حالت را «متصل» بگذاریم — قبلاً رابط «قطع» می‌گفت ولی موتور وصلی می‌ماند.
    if cur_gen() != my_gen {
        let mut c = child; let _ = c.kill();
        return Err("کنسل شد".into());
    }
    // تأییدِ واقعی پیش از دست‌زدن به پراکسیِ سیستم: اگر سرور مرده/گرفتارِ فیلترینگ باشد
    // پراکسیِ ویندوز دست‌نخورده می‌ماند و اینترنتِ کاربر قطع نمی‌شود.
    if !probe_proxy_quick(port) {
        let mut c = child; let _ = c.kill();
        let _ = std::fs::remove_file(&tmp);
        log("⛔ این سرور از داخل تونل جواب نداد — پراکسیِ سیستم دست‌نخورده ماند (اینترنتت قطع نشد)");
        return Err("این سرور جواب نداد — سرور دیگری را امتحان کن".into());
    }
    if !probe_volume(Some(port)) {
        let mut c = child; let _ = c.kill();
        let _ = std::fs::remove_file(&tmp);
        log("⛔ تونل وصل می‌شود ولی داده رد نمی‌کند (گیرکردنِ حجمی) — پراکسیِ سیستم دست‌نخورده ماند");
        return Err("این سرور روی اینترنتِ تو داده رد نمی‌کند — سرور دیگری را امتحان کن".into());
    }
    if !set_proxy(&format!("127.0.0.1:{port}")) {
        let mut c = child; let _ = c.kill(); let _ = c.wait();
        let _ = std::fs::remove_file(&tmp);
        return Err("ویندوز نتوانست پراکسیِ شبگرد را فعال کند؛ وضعیتِ قبلی بازیابی شد".into());
    }
    log(format!("✅ متصل شد (پراکسیِ سیستم روی {})", port));
    caps::note(link, frag_used, true);   // این حالت برای همین کانفیگ کار کرد
    let gen = {
        let mut gme = eng().lock().unwrap();
        gme.gen += 1;
        gme.child = Some(child); gme.exe = Some(exe); gme.connected = true; gme.link = Some(link.to_string()); gme.cfg = Some(tmp); gme.port = port;
        gme.mport = if is_wg { 0 } else { mport };
        gme.frag_active = frag_used; gme.mux_active = mux_on;
        gme.gen
    };
    std::thread::spawn(move || watchdog(gen)); // Kill Switch / اتصالِ مجدد
    verify_async(port, gen); // از نسلِ واقعیِ نشست استفاده کن؛ my_gen با ثبت اتصال منقضی شده است.
    Ok(())
}

// اطلاعاتِ خروجیِ واقعی (از داخلِ تونل) — کشور/شهرِ درست، نه برچسبِ اشتباهِ کانفیگ.
pub fn exit_info() -> NetInfo {
    let empty = || NetInfo { isp: String::new(), ip: String::new(), cc: String::new(), country: String::new() };
    let (port, is_tun, connected) = { let g = eng().lock().unwrap(); (g.port, g.sb.is_some(), g.connected) };
    if !connected { return empty(); }
    // حالتِ TUN: کلِ سیستم از تونل می‌رود، پس درخواستِ مستقیم (بدونِ پراکسی) هم از تونل خارج می‌شود
    let agent = if is_tun {
        ureq::AgentBuilder::new().timeout(Duration::from_secs(6)).build()
    } else {
        if port == 0 { return empty(); }
        let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { return empty(); };
        ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(6)).build()
    };
    // ⚠️ ترتیب = زمانِ انتظارِ کاربر: اندازه‌گیری روی تونلِ همین ماشین داد
    // ip-api ۴۷۰–۶۵۰ms، ip.sb ۷۸۰–۱۷۸۰ms، traceِ کلادفلر ۹۴۰–۱۶۴۰ms.
    // ip-api اول می‌آید چون هم سریع‌ترین است هم ISP/شهر می‌دهد.
    for url in ["http://ip-api.com/json/?fields=query,isp,org,countryCode,country,city", "https://api.ip.sb/geoip"] {
        let Ok(resp) = agent.get(url).set("User-Agent", "Mozilla/5.0").call() else { continue };
        let Ok(txt) = resp.into_string() else { continue };
        let Ok(j) = serde_json::from_str::<Value>(&txt) else { continue };
        let ip = j["ip"].as_str().or_else(|| j["query"].as_str()).unwrap_or("").to_string();
        if ip.is_empty() { continue; }
        let country = j["country"].as_str().or_else(|| j["country_name"].as_str()).unwrap_or("").to_string();
        let cc = j["country_code"].as_str().or_else(|| j["countryCode"].as_str()).unwrap_or("").to_string();
        let city = j["city"].as_str().unwrap_or("");
        let isp = j["isp"].as_str().or_else(|| j["organization"].as_str()).or_else(|| j["org"].as_str()).unwrap_or("").to_string();
        log(format!("خروجیِ واقعی: {} {} ({})", country, city, ip));
        return NetInfo { isp, ip, cc: if cc.len() == 2 { cc } else { String::new() },
                         country: if city.is_empty() { country } else { format!("{country} · {city}") } };
    }
    // آخرین راه: traceِ کلادفلر (متنِ ساده — همان دامنه‌ای که خودِ تونل تست می‌کند).
    // IP و کدِ کشور را می‌دهد، فقط بدونِ ISP/شهر.
    if let Ok(resp) = agent.get("https://www.cloudflare.com/cdn-cgi/trace").call() {
        if let Ok(txt) = resp.into_string() {
            let (mut ip, mut cc) = (String::new(), String::new());
            for line in txt.lines() {
                if let Some(v) = line.strip_prefix("ip=") { ip = v.trim().to_string(); }
                else if let Some(v) = line.strip_prefix("loc=") { cc = v.trim().to_string(); }
            }
            if !ip.is_empty() {
                log(format!("خروجیِ واقعی (trace): {} ({})", cc, ip));
                return NetInfo { isp: String::new(), ip, cc: if cc.len() == 2 { cc } else { String::new() },
                                 country: String::new() };
            }
        }
    }
    NetInfo { isp: String::new(), ip: String::new(), cc: String::new(), country: String::new() }
}

pub fn disconnect() {
    let mut gme = eng().lock().unwrap();
    let was = gme.connected;
    gme.gen += 1; // watchdog را متوقف کن (تا بعد از قطع، دوباره وصل نکند)
    let sb = gme.sb.take();
    let stop = gme.stop.take();
    if let Some(mut c) = gme.child.take() { let _ = c.kill(); let _ = c.wait(); }
    if let Some(p) = gme.cfg.take() { let _ = std::fs::remove_file(p); }
    if let Some(p) = gme.chain_cfg.take() { let _ = std::fs::remove_file(p); }
    gme.connected = false; gme.link = None; gme.port = 0; gme.mport = 0;
    gme.frag_active = false; gme.mux_active = false;
    drop(gme);
    vpeen::stop();   // پراکسیِ VPeeN (داخلِ خودِ اپ) خاموش شود
    let _ = std::fs::remove_file(access_log_path());  // لاگِ فعالیت روی دیسک نماند
    match sb {
        // حالتِ TUN/گیم: تونل را ببند (رَپِر تمیز می‌بندد؛ رجیستریِ پراکسی را دست نزن)
        // پراکسی را دست نزن (وگرنه v2rayNِ علی خراب می‌شود)
        Some(h) => { stop_tun(h, &stop); if was { log(if stop.is_some() { "گیم قطع شد — بوستِ شبکه برگشت، مسیریابی آزاد شد" } else { "TUN قطع شد — مسیریابیِ سیستم آزاد شد" }); } }
        // حالتِ پراکسی: پراکسیِ قبلی (v2rayN/nekobox) را برگردان
        None => { unset_proxy(); if was { log("قطع شد — پراکسیِ قبلی برگردانده شد"); } }
    }
}

pub fn is_connected() -> bool { eng().lock().unwrap().connected }

// (Fragment, Mux) واقعاً اعمال‌شده در اتصالِ فعلی — UI برای نشان‌دادنِ وضعیتِ درست
pub fn opts_state() -> (bool, bool) {
    let g = eng().lock().unwrap();
    if !g.connected { (false, false) } else { (g.frag_active, g.mux_active) }
}

// ==========================================================================
//   Cloudflare WARP — سرورِ مجانی، نامحدود و رسمیِ کلادفلر
//   خودمان یک کلیدِ X25519 می‌سازیم و در API عمومیِ WARP ثبت‌نام می‌کنیم
//   (همان کاری که خودِ اپِ 1.1.1.1 می‌کند). خروجی یک endpointِ WireGuard است
//   که sing-box اجرا می‌کند — بدونِ نیاز به اکانت، بدونِ نیاز به کانفیگِ کسی.
// ==========================================================================
const WARP_PEER_PUB: &str = "bmXOC+F1FxEMF9dyiK2H5/1SUtzH0JuVo51h2wPfgyo=";

fn warp_file() -> PathBuf { app_data_dir().join("warp.json") }

// ثبت‌نامِ تازه در WARP و ذخیره‌ی نتیجه (یک‌بار کافی است)
pub fn warp_register() -> Result<Value, String> {
    use base64::Engine as _;
    use rand_core::OsRng;
    let secret = x25519_dalek::StaticSecret::random_from_rng(OsRng);
    let public = x25519_dalek::PublicKey::from(&secret);
    let b64 = base64::engine::general_purpose::STANDARD;
    let priv_b64 = b64.encode(secret.to_bytes());
    let pub_b64 = b64.encode(public.as_bytes());

    let body = json!({
        "key": pub_b64,
        "install_id": "",
        "fcm_token": "",
        "tos": chrono_now(),
        "model": "PC",
        "serial_number": "",
        "locale": "en_US"
    });
    // مهم: API کلادفلر از داخلِ ایران مستقیم فیلتر است (تست شد: تایم‌اوت).
    // پس اگر همین حالا به یک سرور وصلیم، ثبت‌نام را از داخلِ همان تونل می‌فرستیم.
    let (port, is_tun, connected) = { let g = eng().lock().unwrap(); (g.port, g.sb.is_some(), g.connected) };
    let agent = if connected && !is_tun && port > 0 {
        match ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) {
            Ok(px) => ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(30)).build(),
            Err(_) => ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build(),
        }
    } else {
        ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build()
    };
    let resp = agent.post("https://api.cloudflareclient.com/v0a4005/reg")
        .set("User-Agent", "okhttp/3.12.1")
        .set("CF-Client-Version", "a-6.30-3596")
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(|e| format!("ثبت‌نامِ WARP نشد (API کلادفلر از ایران فیلتر است — اول به یک سرور وصل شو، بعد WARP را بزن): {e}"))?;
    let j: Value = resp.into_json().map_err(|e| e.to_string())?;

    let v4 = j["config"]["interface"]["addresses"]["v4"].as_str().unwrap_or("172.16.0.2").to_string();
    let v6 = j["config"]["interface"]["addresses"]["v6"].as_str().unwrap_or("").to_string();
    let peer_pub = j["config"]["peers"][0]["public_key"].as_str().unwrap_or(WARP_PEER_PUB).to_string();
    let endpoint = j["config"]["peers"][0]["endpoint"]["host"].as_str().unwrap_or("162.159.192.1:2408").to_string();
    // ⚠️ حیاتی: کلادفلر ۳ بایتِ «reserved» در هدرِ WireGuard را با client_id چک می‌کند؛
    // اگر صفر بفرستیم پکت‌ها بی‌صدا دور ریخته می‌شوند («وصل است ولی هیچی لود نمی‌شود»).
    let cid = j["config"]["client_id"].as_str().unwrap_or("");
    let reserved = b64_safe(cid).unwrap_or_else(|| public.as_bytes()[..3].to_vec());
    let saved = json!({ "private_key": priv_b64, "v4": v4, "v6": v6,
                        "peer_public": peer_pub, "endpoint": endpoint, "reserved": reserved });
    let _ = std::fs::write(warp_file(), serde_json::to_vec_pretty(&saved).unwrap_or_default());
    log("✅ WARP ثبت‌نام شد (مجانی و نامحدود)");
    Ok(saved)
}

fn chrono_now() -> String {
    // زمانِ ISO تقریبی — API فقط قالب را می‌خواهد
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    let days = secs / 86400;
    let (y, m, d) = civil_from_days(days as i64);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z", y, m, d,
            (secs / 3600) % 24, (secs / 60) % 60, secs % 60)
}
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// آماده بودنِ WARP فقط «وجودِ فایل» نیست — فایلِ قدیمیِ بدونِ reserved عملاً بی‌فایده است
// (کلادفلر پکت‌هایش را دور می‌ریزد)، پس false برمی‌گردانیم تا خودکار دوباره ثبت‌نام شود.
pub fn warp_ready() -> bool {
    let Ok(txt) = std::fs::read_to_string(warp_file()) else { return false };
    let Ok(w) = serde_json::from_str::<Value>(&txt) else { return false };
    let ok = w["private_key"].as_str().map(|s| !s.is_empty()).unwrap_or(false)
        && w["reserved"].as_array().map(|a| a.len() == 3).unwrap_or(false);
    if !ok { let _ = std::fs::remove_file(warp_file()); }
    ok
}

// ==========================================================================
//   اسکنرِ endpointِ WARP — همان ترفندی که Aether را «سریع» می‌کند
//   کلادفلر ده‌ها IP و پورت برای WARP دارد. در ایران بعضی‌ها فیلتر/کندند و
//   بعضی‌ها باز. اینجا واقعاً هرکدام را با sing-box بالا می‌آوریم و از داخلش
//   یک درخواستِ واقعی می‌زنیم؛ سریع‌ترینِ کارآمد را نگه می‌داریم.
//   (تستِ نتِ علی نشان داد UDP باز است و فقط endpointهای معروف بسته‌اند.)
// ==========================================================================
const WARP_PORTS: &[u16] = &[2408, 500, 1701, 4500, 8886, 880, 891, 903, 943, 955, 1018, 1387, 2371, 3138, 7156, 8319];
const WARP_NETS: &[&str] = &[
    "162.159.192", "162.159.193", "162.159.195",
    "188.114.96", "188.114.97", "188.114.98", "188.114.99",
];

fn warp_candidates(max: usize) -> Vec<String> {
    // ترکیبِ شبه‌تصادفیِ پایدار (بدونِ نیاز به کتابخانه‌ی rand)
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(7);
    let mut out = Vec::new();
    let mut i = seed as usize;
    while out.len() < max {
        i = i.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let net = WARP_NETS[(i >> 13) % WARP_NETS.len()];
        let host = 1 + ((i >> 21) % 254);
        let port = WARP_PORTS[(i >> 31) % WARP_PORTS.len()];
        let ep = format!("{net}.{host}:{port}");
        if !out.contains(&ep) { out.push(ep); }
    }
    out
}

// یک endpoint را واقعاً امتحان می‌کند؛ خروجی: تأخیر (ms) یا None
fn try_warp_endpoint(ep: &str) -> Option<i32> {
    let port = free_port();
    let mut cfg = build_warp_config(port, None)?;
    // endpointِ کاندید را جایگزین کن
    let (host, p) = ep.rsplit_once(':')?;
    cfg["endpoints"][0]["peers"][0]["address"] = json!(host);
    cfg["endpoints"][0]["peers"][0]["port"] = json!(p.parse::<u16>().ok()?);
    let tmp = std::env::temp_dir().join(format!("wscan_{}_{}.json", std::process::id(), port));
    std::fs::write(&tmp, serde_json::to_vec(&cfg).ok()?).ok()?;
    let mut child = Command::new(bin("sing-box.exe")).arg("run").arg("-c").arg(&tmp)
        .creation_flags(NOWIN).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped())
        .spawn().ok()?;
    attach_core_log(&mut child);
    adopt(child.id());
    let res = (|| {
        if !port_up(port, 3000) { return None; }
        let px = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")).ok()?;
        let agent = ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(5)).build();
        let t0 = Instant::now();
        let ms = match agent.get("http://cp.cloudflare.com/generate_204").call() {
            Ok(r) if r.status() == 204 || r.status() == 200 => t0.elapsed().as_millis() as i32,
            _ => return None,
        };
        // endpointی که خروجی‌اش داخلِ ایران است هیچ فایده‌ای ندارد
        if exit_cc_via(port) == "IR" { return None; }
        // سرعت هم مهم است: بعضی endpointها پینگِ خوب ولی پهنای باندِ افتضاح دارند
        // (علی گزارش داد WARP وصل می‌شود ولی چیزی لود نمی‌شود). ۲۵۶ کیلوبایت تست.
        let t1 = Instant::now();
        let kbps = match agent.get("http://speed.cloudflare.com/__down?bytes=262144").call() {
            Ok(r) => {
                let mut buf = Vec::new();
                if r.into_reader().read_to_end(&mut buf).is_err() { return None; }
                (buf.len() as f64 / 1024.0) / t1.elapsed().as_secs_f64().max(0.001)
            }
            Err(_) => return None,
        };
        if kbps < 120.0 { return None; }          // زیرِ ~۱ مگابیت = عملاً بی‌فایده
        // امتیاز: پینگ جریمه می‌شود، سرعت پاداش (کمترین بهتر)
        Some(ms - (kbps.min(4000.0) / 40.0) as i32)
    })();
    let _ = child.kill();
    let _ = std::fs::remove_file(&tmp);
    res
}

// اسکن: بهترین endpoint را پیدا و ذخیره می‌کند
pub fn warp_scan(count: usize) -> Result<String, String> {
    if !warp_ready() { warp_register()?; }
    let cands = warp_candidates(count.clamp(8, 60));
    log(format!("اسکنِ {} endpointِ کلادفلر برای WARP…", cands.len()));
    let mut best: Option<(i32, String)> = None;
    for ep in cands {
        if let Some(ms) = try_warp_endpoint(&ep) {
            log(format!("  ✅ {ep} → {ms}ms"));
            if best.as_ref().map(|(b, _)| ms < *b).unwrap_or(true) { best = Some((ms, ep)); }
            // اگر خیلی خوب بود، ادامه نده
            if best.as_ref().map(|(b, _)| *b < 200).unwrap_or(false) { break; }
        }
    }
    match best {
        Some((ms, ep)) => {
            // در فایلِ WARP ذخیره کن تا اتصالِ بعدی از همین برود
            if let Ok(txt) = std::fs::read_to_string(warp_file()) {
                if let Ok(mut w) = serde_json::from_str::<Value>(&txt) {
                    w["endpoint"] = json!(ep);
                    let _ = std::fs::write(warp_file(), serde_json::to_vec_pretty(&w).unwrap_or_default());
                }
            }
            log(format!("✅ بهترین endpointِ WARP: {ep} ({ms}ms)"));
            Ok(format!("{ep}|{ms}"))
        }
        None => Err("هیچ endpointِ کلادفلری روی نتِ تو باز نبود — دوباره اسکن کن یا از حاملِ سرور استفاده کن".into()),
    }
}

// ==========================================================================
//   WireGuard — کانفیگِ استانداردِ .conf (Windscribe / Proton / هر سرویسی)
//   کاربر با اکانتِ *خودش* از سایتِ آن سرویس کانفیگ می‌گیرد و اینجا پیست می‌کند.
//   این کاملاً مجاز است: از تیرِ مجانیِ خودشان با اکانتِ خودت استفاده می‌کنی.
//   لینکِ داخلیِ ما: wg://<base64 of the .conf>
// ==========================================================================
pub fn is_wireguard(link: &str) -> bool { link.trim().to_lowercase().starts_with("wg://") }

fn parse_wg_conf(conf: &str) -> Option<Value> {
    let (mut priv_key, mut addrs, mut mtu) = (String::new(), Vec::new(), 0u32);
    let (mut peer_pub, mut psk, mut endpoint) = (String::new(), String::new(), String::new());
    let mut section = "";
    for raw in conf.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() { continue; }
        if line.starts_with('[') { section = if line.eq_ignore_ascii_case("[Peer]") { "peer" } else { "iface" }; continue; }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_lowercase(), v.trim().to_string());
        match (section, k.as_str()) {
            ("iface", "privatekey") => priv_key = v,
            ("iface", "address") => addrs = v.split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect(),
            ("iface", "mtu") => mtu = v.parse().unwrap_or(0),
            ("peer", "publickey") => peer_pub = v,
            ("peer", "presharedkey") => psk = v,
            ("peer", "endpoint") => endpoint = v,
            _ => {}
        }
    }
    if priv_key.is_empty() || peer_pub.is_empty() || endpoint.is_empty() || addrs.is_empty() { return None; }
    // endpoint می‌تواند host:port یا [v6]:port باشد
    let (host, port) = endpoint.rsplit_once(':')?;
    let host = host.trim_matches(|c| c == '[' || c == ']').to_string();
    let mut peer = json!({
        "address": host, "port": port.parse::<u16>().ok()?,
        "public_key": peer_pub, "allowed_ips": ["0.0.0.0/0", "::/0"]
    });
    if !psk.is_empty() { peer["pre_shared_key"] = json!(psk); }
    Some(json!({
        "type": "wireguard", "tag": "wg",
        "address": addrs,
        "private_key": priv_key,
        "mtu": if mtu > 0 { mtu } else { 1420 },
        "peers": [peer]
    }))
}

// اسمِ خوانا برای نمایش در لیست
pub fn wg_name(link: &str) -> Option<String> {
    let conf = String::from_utf8(b64_safe(link.trim().trim_start_matches("wg://").trim_start_matches("WG://"))?).ok()?;
    let ep = conf.lines().find(|l| l.trim().to_lowercase().starts_with("endpoint"))?;
    let host = ep.split('=').nth(1)?.trim().rsplit_once(':').map(|(h, _)| h.to_string())?;
    Some(format!("WireGuard · {host}"))
}

// carrier: اگر داده شود، ترافیکِ WireGuard از داخلِ همان سرور (TCP) رد می‌شود.
// این تنها راهِ کارکردنِ WireGuard/WARP روی نت‌هایی است که UDP را بسته‌اند (سامانتل).
fn wg_config_with_carrier(ep: Value, port: u16, carrier: Option<&str>, apps: &[String]) -> Option<Value> {
    let mut ep = ep;
    let mut outs = vec![json!({ "type": "direct", "tag": "direct" })];
    if let Some(link) = carrier {
        let mut ob = singbox_outbound(link)?;
        ob["tag"] = json!("carrier");
        // MTU کمتر چون یک لایه‌ی تونل اضافه شده
        ep["mtu"] = json!(1280);
        ep["detour"] = json!("carrier");
        outs.insert(0, ob);
    }
    let mut route = json!({ "final": "wg", "default_domain_resolver": { "server": "l" } });
    let app_rules = app_rules_singbox(apps, "wg");
    if !app_rules.is_empty() {
        route["find_process"] = json!(true);
        route["rules"] = json!(app_rules);
    }
    route["default_domain_resolver"] = json!({ "server": "bootstrap-dns" });
    Some(json!({
        "log": { "level": "info", "timestamp": true, "output": access_log_path().to_string_lossy() },
        "dns": { "servers": [
            { "tag": "bootstrap-dns", "type": "https", "server": "1.1.1.1",
              "server_port": 443, "path": "/dns-query",
              "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "direct" },
            { "tag": "l", "type": "local" }
        ], "final": "l" },
        "inbounds": [{ "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": port }],
        "endpoints": [ ep ],
        "outbounds": outs,
        "route": route
    }))
}

fn build_wg_config_via(link: &str, port: u16, carrier: Option<&str>, apps: &[String]) -> Option<Value> {
    let conf = String::from_utf8(b64_safe(link.trim().trim_start_matches("wg://").trim_start_matches("WG://"))?).ok()?;
    let ep = parse_wg_conf(&conf)?;
    wg_config_with_carrier(ep, port, carrier, apps)
}

// ==========================================================================
//   بازکردنِ اپ‌های ویندوز (UWP/Store) روی پراکسیِ محلی
//   اپ‌های Store داخلِ AppContainer اجرا می‌شوند و ویندوز اتصالشان به
//   127.0.0.1 را می‌بندد. نتیجه: حتی وقتی پراکسیِ سیستم ست است، Microsoft Store
//   و اپ‌های UWP به پراکسیِ ما نمی‌رسند و باز نمی‌شوند.
//   دستورِ رسمیِ ویندوز برای معافیت: CheckNetIsolation LoopbackExempt
//   (یک‌بار لازم است و برگشت‌پذیر است — با remove_uwp_exempt پاک می‌شود.)
// ==========================================================================
const UWP_PS: &str = r#"$ErrorActionPreference='SilentlyContinue'
$n=0
foreach($p in Get-AppxPackage){
  if($p.PackageFamilyName){
    CheckNetIsolation LoopbackExempt -a -n="$($p.PackageFamilyName)" | Out-Null
    $n++
  }
}
Write-Output "exempted:$n"
"#;

pub fn uwp_exempt() -> Result<String, String> {
    let ps = std::env::temp_dir().join(format!("shabgard_uwp_{}.ps1", std::process::id()));
    std::fs::write(&ps, UWP_PS).map_err(|e| e.to_string())?;
    let params = format!("-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\"",
                         ps.to_string_lossy());
    let h = spawn_elevated(std::path::Path::new("powershell.exe"), &params)
        .ok_or_else(|| "برای این کار باید «Yes» را در پنجره‌ی ادمین بزنی".to_string())?;
    // منتظرِ پایان (حداکثر ۹۰ ثانیه — تعدادِ اپ‌ها زیاد است)
    for _ in 0..360 {
        if !handle_alive(h) { break; }
        std::thread::sleep(Duration::from_millis(250));
    }
    kill_handle(h);
    let _ = std::fs::remove_file(&ps);
    log("✅ اپ‌های ویندوز (Store/UWP) اجازه‌ی استفاده از پراکسیِ محلی گرفتند");
    Ok("ok".into())
}

// ==========================================================================
//   پس‌دادنِ حافظه — وقتی اپ می‌رود تو سینی، حافظه‌ی کاری را به ویندوز برگردان
//   (WebView2 چند پروسه دارد و هر کدام صفحاتِ بلااستفاده نگه می‌دارد. این کار
//   حافظه را آزاد می‌کند؛ به‌محضِ باز شدنِ پنجره خودش برمی‌گردد.)
// ==========================================================================
#[repr(C)]
struct ProcEntry32 {
    size: u32, usage: u32, pid: u32, default_heap: usize, module_id: u32,
    threads: u32, parent_pid: u32, pri_class_base: i32, flags: u32, exe: [u16; 260],
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut core::ffi::c_void;
    fn Process32FirstW(snap: *mut core::ffi::c_void, e: *mut ProcEntry32) -> i32;
    fn Process32NextW(snap: *mut core::ffi::c_void, e: *mut ProcEntry32) -> i32;
    fn SetProcessWorkingSetSize(h: *mut core::ffi::c_void, min: usize, max: usize) -> i32;
}

pub fn trim_memory() {
    let me = std::process::id();
    // ۱) خودمان
    trim_pid(me);
    // ۲) بچه‌های WebView2 (چند سطح)
    let mut targets = vec![me];
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x0000_0002 /*TH32CS_SNAPPROCESS*/, 0);
        if snap.is_null() || snap as isize == -1 { return; }
        // سه دور برای گرفتنِ نوه‌ها
        for _ in 0..3 {
            let mut e: ProcEntry32 = std::mem::zeroed();
            e.size = std::mem::size_of::<ProcEntry32>() as u32;
            let mut ok = Process32FirstW(snap, &mut e);
            while ok != 0 {
                if targets.contains(&e.parent_pid) && !targets.contains(&e.pid) {
                    targets.push(e.pid);
                }
                ok = Process32NextW(snap, &mut e);
            }
        }
        CloseHandle(snap);
    }
    for pid in targets.into_iter().filter(|p| *p != me) { trim_pid(pid); }
}

fn trim_pid(pid: u32) {
    unsafe {
        // PROCESS_SET_QUOTA | PROCESS_QUERY_INFORMATION
        let h = OpenProcess(0x0100 | 0x0400, 0, pid);
        if !h.is_null() {
            // (usize::MAX, usize::MAX) = «همه‌ی صفحاتِ بلااستفاده را پس بده»
            SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
            CloseHandle(h);
        }
    }
}

// ── اجرا هنگامِ روشن شدنِ ویندوز ──────────────────────────────────────────
// از کلیدِ Run کاربر استفاده می‌کنیم (بدونِ نیاز به ادمین). با `--tray` بالا
// می‌آید تا مزاحمِ کاربر نشود.
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

pub fn autostart_get() -> bool {
    if let Ok(out) = Command::new("reg").args(["query", RUN_KEY, "/v", "Shabgard"])
        .creation_flags(NOWIN).output() { out.status.success() } else { false }
}

pub fn autostart_set(on: bool) -> Result<(), String> {
    // پورتابل = صفر ردِ سیستم. استارتاپ ویندوز در این حالت غیرفعال است.
    if portable_root().is_some() {
        log("در حالتِ پورتابل، استارتاپِ خودکار غیرفعال است (بدونِ ردِ سیستم)");
        return Err("پورتابل".into());
    }
    if on {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\" --tray", exe.to_string_lossy());
        let out = Command::new("reg")
            .args(["add", RUN_KEY, "/v", "Shabgard", "/t", "REG_SZ", "/d", &val, "/f"])
            .creation_flags(NOWIN).output().map_err(|e| e.to_string())?;
        if !out.status.success() { return Err("ثبت در استارتاپ نشد".into()); }
        log("اجرا هنگامِ روشن شدنِ ویندوز: روشن");
    } else {
        let _ = Command::new("reg").args(["delete", RUN_KEY, "/v", "Shabgard", "/f"])
            .creation_flags(NOWIN).output();
        log("اجرا هنگامِ روشن شدنِ ویندوز: خاموش");
    }
    Ok(())
}

// کانفیگِ sing-box برای WARP (پراکسیِ محلی — بدونِ نیاز به ادمین)
fn build_warp_config(port: u16, carrier: Option<&str>) -> Option<Value> {
    let txt = std::fs::read_to_string(warp_file()).ok()?;
    let w: Value = serde_json::from_str(&txt).ok()?;
    let v4 = w["v4"].as_str()?;
    let v6 = w["v6"].as_str().unwrap_or("");
    let ep = w["endpoint"].as_str().unwrap_or("162.159.192.1:2408");
    let (host, p) = ep.rsplit_once(':')?;
    let mut addrs = vec![format!("{v4}/32")];
    if !v6.is_empty() { addrs.push(format!("{v6}/128")); }
    let reserved: Vec<u32> = w["reserved"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as u32)).collect())
        .unwrap_or_else(|| vec![0, 0, 0]);
    let ep = json!({
        "type": "wireguard", "tag": "wg",
        "address": addrs,
        "private_key": w["private_key"],
        "mtu": 1280,
        "peers": [{
            "address": host.trim_matches(|c| c == '[' || c == ']'),
            "port": p.parse::<u16>().unwrap_or(2408),
            "public_key": w["peer_public"],
            "allowed_ips": ["0.0.0.0/0", "::/0"],
            "reserved": reserved
        }]
    });
    wg_config_with_carrier(ep, port, carrier, &[])
}

// ==========================================================================
//   gool — WARP داخلِ WARP (دو زنجیره‌ی WireGuard پشتِ سر هم)
//   چرا مفید است: (۱) محلِ مجازیِ خروج عوض می‌شود و گاهی از throttle/بلاکِ
//   ISP رد می‌شود، (۲) لایه‌ی دوم الگوی ترافیک را عوض می‌کند.
//   هزینه‌اش کمی پینگِ بیشتر است، پس فقط وقتی استفاده می‌شود که کاربر بخواهد
//   یا حالتِ ساده جواب ندهد. (همان ترفندِ warp-plus/Aether)
// ==========================================================================
fn build_gool_config(port: u16, outer: &Value, inner: &Value) -> Option<Value> {
    // لایهٔ دوم «هویتِ مستقل» دارد — کلادفلر دو session موازی با یک client_id را
    // قبول نمی‌کند و handshakeها همدیگر را می‌اندازند.
    let mk_peer = |reg: &Value| {
        let ep = reg["endpoint"].as_str().unwrap_or("162.159.192.1:2408");
        let (h, p) = ep.rsplit_once(':')?;
        Some(json!({
            "address": h.trim_matches(|c| c == '[' || c == ']'),
            "port": p.parse::<u16>().unwrap_or(2408),
            "public_key": reg["peer_public"],
            "allowed_ips": ["0.0.0.0/0", "::/0"],
            "reserved": reg["reserved"]
        }))
    };
    let mk_addr = |reg: &Value| {
        let v4 = reg["v4"].as_str()?;
        let mut a = vec![format!("{v4}/32")];
        if let Some(v6) = reg["v6"].as_str() { if !v6.is_empty() { a.push(format!("{v6}/128")); } }
        Some(a)
    };
    let outer_peer = mk_peer(outer)?;
    let inner_peer = mk_peer(inner)?;
    let outer_addr = mk_addr(outer)?;
    let inner_addr = mk_addr(inner)?;
    Some(json!({
        "log": { "level": "info", "timestamp": true, "output": access_log_path().to_string_lossy() },
        "dns": { "servers": [
            { "tag": "bootstrap-dns", "type": "https", "server": "1.1.1.1",
              "server_port": 443, "path": "/dns-query",
              "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "direct" },
            { "tag": "l", "type": "local" }
        ], "final": "l" },
        "inbounds": [{ "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": port }],
        "endpoints": [
            { "type": "wireguard", "tag": "warp1", "address": outer_addr,
              "private_key": outer["private_key"].clone(), "mtu": 1280, "peers": [ outer_peer ] },
            // لایهٔ دوم از داخلِ لایهٔ اول می‌رود؛ هویتِ خودش را دارد (MTU کمتر برای سربار)
            { "type": "wireguard", "tag": "warp2", "detour": "warp1", "address": inner_addr,
              "private_key": inner["private_key"].clone(), "mtu": 1180, "peers": [ inner_peer ] }
        ],
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "warp2", "default_domain_resolver": { "server": "bootstrap-dns" } }
    }))
}

// اتصالِ gool — WARP دولایه
pub fn connect_gool() -> Result<(), String> {
    // ثبت‌نام‌ها «وقتی هنوز وصلیم» انجام شود — API کلادفلر از ایران مستقیم فیلتر است.
    // (ترتیب مهم است: اول بیرونی، بعد داخلی با هویتِ مستقل.)
    if !warp_ready() { warp_register()?; }
    let outer: Value = serde_json::from_str(&std::fs::read_to_string(warp_file()).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    log("ثبت‌نامِ هویتِ دوم برای لایهٔ داخلی…");
    let inner = warp_register()?;
    disconnect();
    let my_gen = cur_gen();
    log("در حال اتصالِ gool (WARP داخلِ WARP)…");
    let port = free_port();
    let cfg = build_gool_config(port, &outer, &inner).ok_or_else(|| "کانفیگِ gool ساخته نشد".to_string())?;
    let tmp = std::env::temp_dir().join(format!("shabgard_gool_{}.json", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec(&cfg).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let mut child = Command::new(bin("sing-box.exe")).arg("run").arg("-c").arg(&tmp)
        .creation_flags(NOWIN).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped())
        .spawn().map_err(|e| format!("اجرای gool نشد: {e}"))?;
    attach_core_log(&mut child);
    adopt(child.id());
    if !port_up(port, 12000) || cur_gen() != my_gen {
        let mut c = child; let _ = c.kill();
        if cur_gen() != my_gen { return Err("کنسل شد".into()); }
        return Err("gool بالا نیامد".into());
    }
    let ok = probe_proxy(port);
    if cur_gen() != my_gen { let mut c = child; let _ = c.kill(); return Err("کنسل شد".into()); }
    if ok && exits_iran(port) {
        let mut c = child; let _ = c.kill();
        return Err("gool هم از ایران خارج شد (بی‌فایده)".into());
    }
    if !ok {
        let mut c = child; let _ = c.kill();
        return Err("gool جواب نداد — اول endpoint را اسکن کن".into());
    }
    if !set_proxy(&format!("127.0.0.1:{port}")) {
        let mut c = child; let _ = c.kill(); let _ = c.wait();
        let _ = std::fs::remove_file(&tmp);
        return Err("ویندوز نتوانست پراکسیِ شبگرد را فعال کند؛ وضعیتِ قبلی بازیابی شد".into());
    }
    let gen = {
        let mut g = eng().lock().unwrap();
        g.gen += 1;
        g.child = Some(child); g.exe = Some(bin("sing-box.exe"));
        g.connected = true; g.link = Some("__gool__".into()); g.cfg = Some(tmp);
        g.port = port; g.mport = 0;
        g.gen
    };
    std::thread::spawn(move || watchdog(gen));
    log("✅ gool متصل شد (WARP دولایه)");
    Ok(())
}

// اتصال به WARP (اگر ثبت‌نام نشده، اول ثبت‌نام می‌کند)
pub fn connect_warp(carrier: Option<String>) -> Result<(), String> {
    if !warp_ready() { warp_register()?; }
    disconnect();
    let my_gen = cur_gen();
    log("در حال اتصال به Cloudflare WARP…");
    let port = free_port();
    let cfg = build_warp_config(port, carrier.as_deref()).ok_or_else(|| "کانفیگِ WARP ساخته نشد".to_string())?;
    let tmp = std::env::temp_dir().join(format!("shabgard_warp_{}.json", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec(&cfg).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let mut child = Command::new(bin("sing-box.exe")).arg("run").arg("-c").arg(&tmp)
        .creation_flags(NOWIN).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped())
        .spawn().map_err(|e| format!("اجرای WARP نشد: {e}"))?;
    attach_core_log(&mut child);
    adopt(child.id());
    if !port_up(port, 9000) || cur_gen() != my_gen {
        let mut c = child; let _ = c.kill();
        if cur_gen() != my_gen { return Err("کنسل شد".into()); }
        return Err("WARP بالا نیامد".into());
    }
    let ok = probe_proxy(port);
    if cur_gen() != my_gen { let mut c = child; let _ = c.kill(); return Err("کنسل شد".into()); }
    if ok && exits_iran(port) {
        let mut c = child; let _ = c.kill();
        return Err("WARP از داخلِ ایران خارج شد (بی‌فایده) — راهِ بعدی امتحان می‌شود".into());
    }
    if !ok {
        let mut c = child; let _ = c.kill();
        log("خطا: WARP جواب نداد (شاید نتت UDP را بسته یا WARP فیلتر است)");
        return Err(if carrier.is_some() { "WARP از داخلِ این سرور هم جواب نداد — سرورِ دیگری را امتحان کن".into() }
                   else { "WARP جواب نداد (UDP روی نتت بسته است) — یک سرور انتخاب کن تا WARP از داخلِ آن رد شود".to_string() });
    }
    if !set_proxy(&format!("127.0.0.1:{port}")) {
        let mut c = child; let _ = c.kill(); let _ = c.wait();
        let _ = std::fs::remove_file(&tmp);
        return Err("ویندوز نتوانست پراکسیِ شبگرد را فعال کند؛ وضعیتِ قبلی بازیابی شد".into());
    }
    let gen = {
        let mut g = eng().lock().unwrap();
        g.gen += 1;
        g.child = Some(child); g.exe = Some(bin("sing-box.exe"));
        g.connected = true; g.link = Some("__warp__".into()); g.cfg = Some(tmp);
        g.port = port; g.mport = 0;
        g.gen
    };
    std::thread::spawn(move || watchdog(gen));
    log("✅ WARP متصل شد");
    Ok(())
}

// ==========================================================================
//   VPeeN — شبکهٔ رایگانِ VeePN (به‌جای تبِ Aether)
//   همان شبکه‌ای که افزونهٔ مرورگرِ VeePN استفاده می‌کند، برای کلِ سیستم:
//   بدونِ اکانت و ثبت‌نام. توکنِ مهمان و فهرستِ سرورها از API گرفته می‌شود و
//   یک پراکسیِ محلیِ HTTP داخلِ خودِ اپ بالا می‌آید که هر اتصال را از تونلِ
//   CONNECT-over-TLS سرورهای VeePN رد می‌کند. پراکسیِ سیستم به همان پورت
//   ست می‌شود (مثلِ بقیهٔ تب‌ها) و با هر اتصالِ تازه، قبلی خودکار قطع می‌شود.
// ==========================================================================
// فهرستِ سرورهای رایگان / پینگ هر سرور VPeeN برای رابط کاربری
pub fn vpeen_locations(force: bool) -> Result<Vec<vpeen::Loc>, String> {
    vpeen::locations(force)
}
pub fn vpeen_ping(regions: Vec<String>) -> Vec<(String, i64)> {
    vpeen::ping_regions(regions)
}

// کانفیگِ TUN برای VPeeN: sing-box ترافیکِ کلِ سیستم را می‌گیرد و به HTTP‌ای
// می‌دهد که خودِ پراکسیِ محلیِ VPeeN (داخلِ همین پروسه) بالا آورده است.
fn build_vpeen_tun_config(vport: u16, bypass_iran: bool) -> Value {
    let ir_sufs: Vec<String> = IR_DOMAINS.iter().map(|d| format!(".{d}")).collect();
    let mut rules = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
        // ⚠️ خودِ شبگرد باید مستقیم برود: اتصال‌های TLSِ خودش به سرورهای VeePN
        // نباید وارد TUN شوند، وگرنه حلقه می‌شود.
        json!({ "process_name": ["shabgard.exe"], "outbound": "direct" }),
        json!({ "ip_is_private": true, "outbound": "direct" }),
        json!({ "ip_cidr": ["224.0.0.0/3", "255.255.255.255/32"], "outbound": "direct" }),
    ];
    if bypass_iran {
        rules.push(json!({ "domain_suffix": [".ir"], "outbound": "direct" }));
        rules.push(json!({ "domain": IR_DOMAINS, "outbound": "direct" }));
        rules.push(json!({ "domain_suffix": ir_sufs, "outbound": "direct" }));
    }
    let dns_rules = if bypass_iran {
        json!([
            { "domain_suffix": [".ir"], "server": "local-dns" },
            { "domain": IR_DOMAINS, "server": "local-dns" },
            { "domain_suffix": ir_sufs, "server": "local-dns" }
        ])
    } else { json!([]) };
    json!({
        "log": { "level": "info", "timestamp": true, "output": access_log_path().to_string_lossy() },
        "dns": {
            "servers": [
                // Bootstrap فقط برای resolve کردنِ hostname سرورِ VPN است؛ مستقیم به IP وصل می‌شود
                // تا DNS مسمومِ اپراتور، خودِ اتصالِ تونل را از ابتدا خراب نکند.
                { "tag": "bootstrap-dns", "type": "https", "server": "1.1.1.1",
                  "server_port": 443, "path": "/dns-query",
                  "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "direct" },
                // DNS سایت‌های کاربر از داخلِ تونل می‌رود؛ به bootstrap متکی نیست.
                { "tag": "proxy-dns", "type": "https", "server": "1.1.1.1",
                  "server_port": 443, "path": "/dns-query",
                  "tls": { "enabled": true, "server_name": "cloudflare-dns.com" }, "detour": "proxy" },
                { "tag": "local-dns", "type": "local" }
            ],
            "rules": dns_rules, "final": "proxy-dns", "strategy": "prefer_ipv4"
        },
        "inbounds": [{
            "type": "tun", "tag": "tun-in",
            "address": ["172.19.0.1/30", "fdfe:dcba:9876::1/126"],
            "mtu": 1500, "auto_route": true, "strict_route": false, "stack": "mixed"
        }],
        "outbounds": [
            { "type": "http", "tag": "proxy", "server": "127.0.0.1", "server_port": vport },
            { "type": "direct", "tag": "direct" }
        ],
        "route": {
            "auto_detect_interface": true, "final": "proxy",
            "find_process": true,
            "default_domain_resolver": { "server": "bootstrap-dns" },
            "rules": rules
        }
    })
}

// تأییدِ TUN با یک پروسهٔ بیرونی (curl.exe): ترافیکِ آن از TUN رد می‌شود.
fn probe_via_tun() -> bool {
    for _ in 0..3 {
        let out = Command::new("curl.exe")
            .args(["-s", "--max-time", "6", "https://api.ipify.org"])
            .creation_flags(NOWIN).output();
        if let Ok(o) = out {
            if o.status.success() {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    return true;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(1200));
    }
    false
}

// بالا آوردنِ sing-box در حالتِ TUN برای VPeeN (مثلِ connect_tun ولی بدونِ Fragment/گیم)
fn start_vpeen_tun(vport: u16, my_gen: u64) -> Result<(), String> {
    let mut cfg = build_vpeen_tun_config(vport, true);
    let mport = free_port();
    if mport > 0 {
        cfg["experimental"] = json!({ "clash_api": {
            "external_controller": format!("127.0.0.1:{mport}"), "secret": ""
        } });
    }
    let tmp = std::env::temp_dir().join(format!("shabgard_tun_{}.json", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec_pretty(&cfg).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    if let Ok(out) = Command::new(bin("sing-box.exe")).arg("check").arg("-c").arg(&tmp)
        .creation_flags(NOWIN).output()
    {
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let last = err.lines().last().unwrap_or("").to_string();
            log(format!("کانفیگِ TUNِ VPeeN نامعتبر: {}", last));
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("کانفیگِ TUN نامعتبر: {last}"));
        }
    }
    let pid = std::process::id();
    let ps = std::env::temp_dir().join(format!("shabgard_tun_{pid}.ps1"));
    let flag = std::env::temp_dir().join(format!("shabgard_tunstop_{pid}.flag"));
    let _ = std::fs::remove_file(&flag);
    std::fs::write(&ps, TUN_WRAPPER_PS).map_err(|e| e.to_string())?;
    let sb = bin("sing-box.exe");
    let params = format!(
        "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\" -SingBox \"{}\" -Cfg \"{}\" -StopFlag \"{}\"",
        ps.to_string_lossy(), sb.to_string_lossy(), tmp.to_string_lossy(), flag.to_string_lossy()
    );
    let Some(h) = spawn_elevated(std::path::Path::new("powershell.exe"), &params) else {
        let _ = std::fs::remove_file(&tmp);
        log("TUNِ VPeeN لغو شد (دسترسیِ ادمین رد شد)");
        return Err("برای TUN باید «Yes» را در پنجره‌ی ادمین (UAC) بزنی".into());
    };
    let stop_flag = Some(flag);
    std::thread::sleep(Duration::from_millis(2800));
    if cur_gen() != my_gen || !handle_alive(h) {
        stop_tun(h, &stop_flag);
        let _ = std::fs::remove_file(&tmp);
        return Err(if cur_gen() != my_gen { "کنسل شد".into() } else { "TUN بالا نیامد — درایورِ WinTun یا کانفیگ/سرور مشکل دارد".into() });
    }
    let ok = probe_via_tun();
    if cur_gen() != my_gen { stop_tun(h, &stop_flag); let _ = std::fs::remove_file(&tmp); return Err("کنسل شد".into()); }
    if !ok {
        stop_tun(h, &stop_flag);
        let _ = std::fs::remove_file(&tmp);
        log("خطا: تونلِ TUNِ VPeeN بالا آمد ولی ترافیک رد نشد");
        return Err("تونل بالا آمد ولی ترافیک جواب نداد — سرورِ دیگری را امتحان کن".into());
    }
    let wgen = {
        let mut g = eng().lock().unwrap();
        g.gen += 1;
        g.sb = Some(h); g.stop = stop_flag; g.connected = true; g.link = Some("__vpeen__".into());
        g.cfg = Some(tmp); g.port = vport; g.mport = mport;
        g.child = None; g.exe = None;
        g.frag_active = false; g.mux_active = false;
        g.gen
    };
    std::thread::spawn(move || watchdog(wgen));
    log("✅ VPeeN متصل شد — حالتِ TUN (همه‌ی ترافیک)");
    Ok(())
}

pub fn connect_vpeen(region: Option<String>, mode: String) -> Result<(), String> {
    disconnect();
    let my_gen = cur_gen();
    let tun = mode == "tun";
    match region.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        Some(r) => log(format!("در حال اتصال با VPeeN (شبکهٔ رایگانِ VeePN) — سرورِ {r}…")),
        None => log("در حال اتصال با VPeeN (شبکهٔ رایگانِ VeePN)…"),
    }
    let port = vpeen::start_region(region.as_deref())?;
    if cur_gen() != my_gen {
        vpeen::stop();
        return Err("کنسل شد".into());
    }
    // تأییدِ واقعی: ترافیک باید از پراکسیِ محلیِ VPeeN رد شود
    let ok = probe_proxy(port);
    if cur_gen() != my_gen { vpeen::stop(); return Err("کنسل شد".into()); }
    if !ok {
        vpeen::stop();
        log("خطا: VPeeN جواب نداد (تونل ترافیک رد نکرد)");
        return Err("VPeeN جواب نداد — سرور یا اینترنت را چک کن و دوباره امتحان کن".into());
    }
    if tun {
        if let Err(e) = start_vpeen_tun(port, my_gen) {
            vpeen::stop();
            return Err(e);
        }
        return Ok(());
    }
    if !set_proxy(&format!("127.0.0.1:{port}")) {
        vpeen::stop();
        return Err("ویندوز نتوانست پراکسیِ شبگرد را فعال کند؛ وضعیتِ قبلی بازیابی شد".into());
    }
    let gen = {
        let mut g = eng().lock().unwrap();
        g.gen += 1;
        g.child = None; g.exe = None;
        g.connected = true; g.link = Some("__vpeen__".into()); g.cfg = None;
        g.port = port; g.mport = 0;
        g.gen
    };
    std::thread::spawn(move || watchdog(gen));
    log("✅ VPeeN متصل شد");
    Ok(())
}

// ==========================================================================
//   مقایسه‌ی مسیر برای بازی — «تونل کمکت می‌کند یا خرابش می‌کند؟»
//   واقعیتِ فنی: عبور از VPN همیشه چند هاپ اضافه می‌کند. فقط وقتی پینگت را
//   *کم* می‌کند که ISP مسیرِ مستقیم را throttle/شکل‌دهی کرده باشد. پس به‌جای
//   ادعا، هر دو را اندازه می‌گیریم و عددِ واقعی را به کاربر می‌دهیم.
// ==========================================================================
#[derive(Serialize, Clone, Default)]
pub struct RouteAdvice { pub direct_ms: i32, pub tunnel_ms: i32, pub better: String }

fn tcp_ms(host: &str, port: u16, tries: u8) -> i32 {
    let Ok(mut it) = std::net::ToSocketAddrs::to_socket_addrs(&format!("{host}:{port}")) else { return -1 };
    let Some(sa) = it.next() else { return -1 };
    let mut best = i32::MAX;
    for _ in 0..tries.max(1) {
        let t0 = Instant::now();
        if TcpStream::connect_timeout(&sa, Duration::from_millis(2500)).is_ok() {
            let ms = t0.elapsed().as_millis() as i32;
            if ms < best { best = ms; }
        }
    }
    if best == i32::MAX { -1 } else { best }
}

// مقصدِ نمونه: سرورهای بازی معمولاً در اروپا هستند
pub fn route_advice() -> RouteAdvice {
    let target = ("speed.cloudflare.com", 443u16);
    let direct = tcp_ms(target.0, target.1, 3);
    let tunnel = {
        let (port, connected) = { let g = eng().lock().unwrap(); (g.port, g.connected) };
        if !connected || port == 0 { -1 } else { live_ping() }
    };
    let better = if direct > 0 && tunnel > 0 {
        if direct + 15 < tunnel { "direct".into() } else if tunnel + 15 < direct { "tunnel".into() } else { "same".into() }
    } else { String::new() };
    log(format!("مقایسه‌ی مسیر — مستقیم: {direct}ms · از تونل: {tunnel}ms → بهتر: {better}"));
    RouteAdvice { direct_ms: direct, tunnel_ms: tunnel, better }
}

// پینگِ زنده‌ی اتصالِ فعلی — از داخلِ همان تونلی که وصلی، نه عددِ کهنه‌ی تست.
pub fn live_ping() -> i32 {
    let (port, is_tun, connected) = { let g = eng().lock().unwrap(); (g.port, g.sb.is_some(), g.connected) };
    if !connected { return -1; }
    // ⚠️ قبلاً هر ۲٫۵ ثانیه یک Agent *تازه* ساخته می‌شد → هر اندازه‌گیری یک اتصالِ
    // کاملِ TCP/TLS از نو بود (۲–۴ برابرِ RTTِ واقعی)؛ روی سرورهای دور «پینگ ۱۵۰۰ms»
    // نشان می‌داد در حالی که RTTِ واقعی چند صد میلی‌ثانیه بود. Agent کش می‌شود تا
    // اتصال باز بماند؛ فقط با عوض‌شدنِ پورت (اتصالِ جدید) از نو ساخته می‌شود.
    static PING_AGENT: Mutex<Option<(u16, bool, ureq::Agent)>> = Mutex::new(None);
    let mut cache = PING_AGENT.lock().unwrap();
    let stale = !matches!(cache.as_ref(), Some((p, t, _)) if *p == port && *t == is_tun);
    if stale {
        let a = if is_tun || port == 0 {
            ureq::AgentBuilder::new().timeout(Duration::from_secs(4)).build()
        } else {
            let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { return -1 };
            ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(4)).build()
        };
        *cache = Some((port, is_tun, a));
    }
    let agent = &cache.as_ref().unwrap().2;
    let t0 = Instant::now();
    match agent.get("http://cp.cloudflare.com/generate_204").call() {
        Ok(r) if r.status() == 204 || r.status() == 200 => t0.elapsed().as_millis() as i32,
        _ => -1,
    }
}

// ظرفیتِ واقعیِ پهنای باند (مگابیت بر ثانیه) — یک دانلودِ کوتاه از داخلِ تونل.
// نتیجه به‌عنوانِ «سقف» استفاده می‌شود تا مصرفِ لحظه‌ای در برابرش نشان داده شود.
pub fn bandwidth_test() -> (f64, f64) {
    let (port, is_tun, connected) = { let g = eng().lock().unwrap(); (g.port, g.sb.is_some(), g.connected) };
    if !connected { return (0.0, 0.0); }
    let agent = if is_tun || port == 0 {
        ureq::AgentBuilder::new().timeout(Duration::from_secs(25)).build()
    } else {
        let Ok(px) = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")) else { return (0.0, 0.0) };
        ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(25)).build()
    };
    // ۸ مگابایت از کلادفلر — به‌اندازه‌ی کافی بزرگ که سرعت واقعی دربیاید،
    // به‌اندازه‌ی کافی کوچک که دیتای کاربر را نخورد.
    // دانلود
    let t0 = Instant::now();
    let mut down = 0.0;
    if let Ok(resp) = agent.get("http://speed.cloudflare.com/__down?bytes=8388608").call() {
        let mut buf = Vec::new();
        if resp.into_reader().read_to_end(&mut buf).is_ok() {
            let secs = t0.elapsed().as_secs_f64().max(0.001);
            down = (buf.len() as f64 * 8.0) / secs / 1_000_000.0;
        }
    }
    // آپلود (۲ مگابایت — کافی برای تخمین، بدونِ هدر رفتنِ دیتا)
    let mut up = 0.0;
    let payload = vec![b'0'; 2 * 1024 * 1024];
    let t1 = Instant::now();
    if agent.post("http://speed.cloudflare.com/__up").send_bytes(&payload).is_ok() {
        let secs = t1.elapsed().as_secs_f64().max(0.001);
        up = (payload.len() as f64 * 8.0) / secs / 1_000_000.0;
    }
    log(format!("تستِ پهنای باند: ↓{:.1} ↑{:.1} Mbps", down, up));
    ((down * 10.0).round() / 10.0, (up * 10.0).round() / 10.0)
}

// ==========================================================================
//   فعالیتِ اینترنت — «چه سایتی الان باز می‌شود»
//   xray یک access-log می‌نویسد؛ هر خط شبیهِ این است:
//     2026/07/27 02:11:03 127.0.0.1:51233 accepted tcp:youtube.com:443 [proxy]
//   ما فقط مقصد را برمی‌داریم، دامنه‌ی ریشه را جدا می‌کنیم و آخرین‌ها را
//   یکتا و شمارش‌شده به رابط می‌دهیم. فایل محلی است و موقعِ قطع پاک می‌شود.
// ==========================================================================
pub fn access_log_path() -> PathBuf {
    app_data_dir().join("activity.log")
}

#[derive(Serialize, Clone)]
pub struct Activity { pub host: String, pub hits: u32, pub last: String }

// rotate کردنِ لاگِ فعالیت — اگر از ۵ مگ بیشتر شد فقط ۱ مگِ آخر نگه داشته می‌شود
// حتماً با seek کار می‌کنیم؛ کلِ فایل (می‌تواند چند گیگ باشد) هیچ‌وقت واردِ RAM نمی‌شود
fn rotate_log_if_big() {
    let p = access_log_path();
    let Ok(meta) = std::fs::metadata(&p) else { return };
    const MAX: u64 = 5 * 1024 * 1024;   // 5 MB
    if meta.len() <= MAX { return; }
    const KEEP: usize = 1024 * 1024;    // 1 MB
    let start = meta.len().saturating_sub(KEEP as u64);
    use std::io::{Read, Seek, SeekFrom, Write};
    let Ok(mut f) = std::fs::File::open(&p) else { return };
    if f.seek(SeekFrom::Start(start)).is_err() { return; }
    let mut tail = Vec::with_capacity(KEEP + 16);
    if f.read_to_end(&mut tail).is_err() { return; }
    drop(f);
    // وسطِ خط بریدیم — خطِ نصفهٔ اولِ تیل را بنداز
    if let Some(pos) = tail.iter().position(|&b| b == b'\n') { tail.drain(..=pos); }
    // درجا کوتاه کن و دم را بنویس (xray با append می‌نویسد، پس بعد از truncate سالم ادامه می‌دهد)
    let Ok(mut w) = std::fs::OpenOptions::new().write(true).open(&p) else { return };
    let _ = w.set_len(0);
    let _ = w.seek(SeekFrom::Start(0));
    let _ = w.write_all(&tail);
    let _ = w.flush();
    log(format!("لاگِ فعالیت rotate شد ({:.1} MB → {:.0} KB)", meta.len() as f64 / 1048576.0, tail.len() as f64 / 1024.0));
}

// از هر هزار بار فراخوانی یک‌بار چک می‌شود (overhead صفر)
pub fn maybe_rotate_log() {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    if COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 1000 != 0 { return; }
    rotate_log_if_big();
}

// چرخهٔ پس‌زمینه — وقتی اپ ساعت‌ها تو سینی است هم لاگ بی‌نهایت بزرگ نمی‌شود
// همان لحظهٔ استارت هم اجرا می‌شود تا لاگِ انباشتهٔ قبلی بلافاصله خالی شود
pub fn start_log_rotator() {
    std::thread::spawn(|| loop {
        rotate_log_if_big();
        std::thread::sleep(std::time::Duration::from_secs(1800));   // هر ۳۰ دقیقه
    });
}

// مقصدِ یک خطِ لاگ.
//   xray:     2026/07/27 02:11:03 ... accepted tcp:youtube.com:443 [proxy]
//   sing-box: 2026-07-27T02:11:03+03:30 INFO outbound/vless[proxy]: outbound connection to youtube.com:443
// چرا هر دو: سرورهای hy2/tuic/wg/anytls و کلِ حالتِ TUN با sing-box اجرا می‌شوند و
// قبلاً فقط لاگِ xray خوانده می‌شد؛ نتیجه: «فعالیتِ اینترنت» همیشه خالی می‌ماند.
fn dest_of_line(line: &str) -> Option<&str> {
    let rest = if let Some(x) = line.split(" accepted ").nth(1) {
        x
    } else if let Some(x) = line.split(" outbound connection to ").nth(1) {
        x
    } else {
        return None;
    };
    let dest = rest.split_whitespace().next()?;
    Some(dest.trim_start_matches("tcp:").trim_start_matches("udp:"))
}

fn parse_activity(txt: &str, limit: usize) -> Vec<Activity> {
    let mut order: Vec<String> = Vec::new();
    let mut map: HashMap<String, (u32, String)> = HashMap::new();
    for line in txt.lines() {
        let Some(dest) = dest_of_line(line) else { continue };
        let host = dest.rsplit_once(':').map(|(h, _)| h).unwrap_or(dest);
        if host.is_empty() || host.parse::<std::net::IpAddr>().is_ok() { continue } // IP خام را نشان نده
        // دامنه‌ی ریشه (www.youtube.com → youtube.com)
        let parts: Vec<&str> = host.split('.').collect();
        let root = if parts.len() >= 3 && parts[0].eq_ignore_ascii_case("www") {
            parts[1..].join(".")
        } else { host.to_string() };
        let time = line.split_whitespace().nth(1).unwrap_or("").to_string();
        let e = map.entry(root.clone()).or_insert_with(|| { order.push(root.clone()); (0, String::new()) });
        e.0 += 1; e.1 = time;
    }
    // تازه‌ترین‌ها اول
    order.reverse();
    order.into_iter().take(limit).filter_map(|h| {
        map.get(&h).map(|(n, t)| Activity { host: h.clone(), hits: *n, last: t.clone() })
    }).collect()
}

pub fn activity(limit: usize) -> Vec<Activity> {
    maybe_rotate_log();
    let p = access_log_path();
    let Ok(data) = std::fs::read(&p) else { return vec![] };
    // فقط انتهای فایل را می‌خوانیم (لاگ می‌تواند بزرگ شود)
    let tail = if data.len() > 100_000 { &data[data.len() - 100_000..] } else { &data[..] };
    parse_activity(&String::from_utf8_lossy(tail), limit)
}


// مصرفِ داده‌ی واقعیِ این اتصال (بایت). از endpointِ سبکِ آمارِ xray خوانده می‌شود.
// خروجی: (بالا‌رفته، پایین‌آمده). اگر در دسترس نبود (TUN/رله/hy2) صفر برمی‌گردد.
pub fn usage() -> (u64, u64) {
    let mport = { let g = eng().lock().unwrap(); if !g.connected { 0 } else { g.mport } };
    if mport == 0 { return (0, 0); }
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(2)).build();
    // xray: /debug/vars — آمارِ تجمعیِ هر outbound
    if let Ok(resp) = agent.get(&format!("http://127.0.0.1:{mport}/debug/vars")).call() {
        if let Ok(txt) = resp.into_string() {
            if let Ok(j) = serde_json::from_str::<Value>(&txt) {
                if let Some(obj) = j["stats"]["outbound"].as_object() {
                    let (mut up, mut down) = (0u64, 0u64);
                    for (tag, v) in obj {
                        if tag == "metrics_in" || tag == "block" { continue; }
                        up += v["uplink"].as_u64().unwrap_or(0);
                        down += v["downlink"].as_u64().unwrap_or(0);
                    }
                    return (up, down);
                }
            }
        }
    }
    // sing-box (hy2/tuic/wg): clash_api آمارِ تجمعی را روی /connections می‌دهد
    // (نه /traffic که یک استریمِ چانک‌دار است و خواندنِ ساده‌اش معطل می‌ماند).
    if let Ok(resp) = agent.get(&format!("http://127.0.0.1:{mport}/connections")).call() {
        if let Ok(txt) = resp.into_string() {
            if let Ok(j) = serde_json::from_str::<Value>(&txt) {
                if j["connections"].is_array() {
                    return (j["uploadTotal"].as_u64().unwrap_or(0),
                            j["downloadTotal"].as_u64().unwrap_or(0));
                }
            }
        }
    }
    (0, 0)
}

// پاک‌سازیِ بازمانده‌های اجرای قبلی (اگر اپ کرش کرد یا با Task Manager بسته شد):
// برای هر جلسه‌ی قبلی پرچمِ توقف می‌گذاریم تا اگر رَپرِ گیم‌بوستش هنوز زنده است،
// تنظیماتِ سیستم را برگرداند و خودش ببندد؛ و فایل‌های کانفیگِ یتیم را پاک می‌کنیم.
pub fn cleanup_stale() {
    restore_proxy_if_stale();
    preserve_legacy_gameboost_states();
    let me = std::process::id();
    let tmp = std::env::temp_dir();
    let Ok(rd) = std::fs::read_dir(&tmp) else { return };
    let mut stop_flags: Vec<PathBuf> = Vec::new();
    let mut stale_files: Vec<PathBuf> = Vec::new();
    let mut sessions = 0usize;

    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        // Wrapperهای Game Boost و TUN خارج از پروسهٔ اصلی اجرا می‌شوند؛
        // بعد از crash باید StopFlag بگیرند تا خودشان sing-box و Wintun را جمع کنند.
        if name.starts_with("shabgard_boost_") && name.ends_with(".ps1") {
            if let Some(pid) = name.strip_prefix("shabgard_boost_")
                .and_then(|v| v.strip_suffix(".ps1"))
                .and_then(|v| v.parse::<u32>().ok()) {
                if pid != me {
                    let flag = tmp.join(format!("shabgard_stop_{pid}.flag"));
                    let _ = std::fs::write(&flag, b"stop");
                    stop_flags.push(flag);
                    sessions += 1;
                }
            }
        } else if name.starts_with("shabgard_tun_") && (name.ends_with(".ps1") || name.ends_with(".json")) {
            if let Some(pid) = name.strip_prefix("shabgard_tun_")
                .and_then(|v| v.split('.').next())
                .and_then(|v| v.parse::<u32>().ok()) {
                if pid != me {
                    let flag = tmp.join(format!("shabgard_tunstop_{pid}.flag"));
                    if !flag.exists() { let _ = std::fs::write(&flag, b"stop"); }
                    if !stop_flags.iter().any(|existing| existing == &flag) {
                        stop_flags.push(flag);
                        sessions += 1;
                    }
                }
            }
        }

        // فایل‌های موقتِ جلسه‌های قدیمی را بعد از توقف wrapper پاک می‌کنیم.
        if (name.starts_with("shabgard_") || name.starts_with("sbtest_") || name.starts_with("sbmulti_"))
            && (name.ends_with(".json") || name.ends_with(".ps1")) {
            let is_recovery_state = name.starts_with("shabgard_boost_") && name.ends_with(".state.json");
            let keep = name.contains(&me.to_string()) || is_recovery_state;
            if !keep { stale_files.push(e.path()); }
        }
    }

    // تا ۱۲ ثانیه به wrapper فرصت بده؛ StopFlag را خودش پس از teardown حذف می‌کند.
    for _ in 0..48 {
        if stop_flags.iter().all(|p| !p.exists()) { break; }
        std::thread::sleep(Duration::from_millis(250));
    }

    for path in stale_files {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // اگر wrapper هنوز StopFlag را برنداشته، فایل‌های لازم برای خروجش را نگه دار.
        let pending_flag = if let Some(pid) = name.strip_prefix("shabgard_boost_")
            .and_then(|v| v.split('.').next()).and_then(|v| v.parse::<u32>().ok()) {
            let flag = tmp.join(format!("shabgard_stop_{pid}.flag"));
            flag.exists()
        } else if let Some(pid) = name.strip_prefix("shabgard_tun_")
            .and_then(|v| v.split('.').next()).and_then(|v| v.parse::<u32>().ok()) {
            let flag = tmp.join(format!("shabgard_tunstop_{pid}.flag"));
            flag.exists()
        } else { false };
        if !pending_flag { let _ = std::fs::remove_file(path); }
    }

    if sessions > 0 {
        log(format!("🧹 {} جلسهٔ قبلیِ TUN/Game Boost برای خروجِ تمیز علامت‌گذاری شد", sessions));
    }
}
// ── پاک‌سازیِ کاملِ داده‌های محلی (دکمهٔ «حریم خصوصی» در تنظیمات) ─────────────
// لاگِ فعالیت و فایل‌های موقت را پاک می‌کند؛ فایلِ rollback سیستم را عمداً نگه می‌دارد
// تا پاک‌سازیِ حریم خصوصی باعث جا ماندنِ تنظیماتِ Game Boost نشود. اتصالِ فعال دست نمی‌خورد.
// خروجی: (تعدادِ فایلِ پاک‌شده، حجمِ آزادشده به بایت)
pub fn wipe_privacy_data() -> (u32, u64) {
    let mut files = 0u32;
    let mut bytes = 0u64;
    let rm = |p: &PathBuf, files: &mut u32, bytes: &mut u64| {
        if let Ok(m) = std::fs::metadata(p) {
            if m.is_file() {
                let sz = m.len();
                if std::fs::remove_file(p).is_ok() { *files += 1; *bytes += sz; }
            }
        }
    };
    // لاگِ فعالیت (سابقهٔ سایت‌هایی که باز شده — مهم‌ترین داده)
    rm(&access_log_path(), &mut files, &mut bytes);
    // حافظهٔ تواناییِ کانفیگ‌ها (نامِ سرورها داخلش هست)
    rm(&app_data_dir().join("caps.json"), &mut files, &mut bytes);
    // وضعیتِ پراکسیِ قبلی — فقط وقتی «وصل نیستیم» پاک شود؛ این فایل حافظهٔ
    // پراکسیِ اصلی کاربر است و پاک‌کردنش وسطِ جلسه یعنی بعد از قطع، پراکسیِ
    // قبلیِ او (مثلاً v2rayN) از بین می‌رود.
    if !eng().lock().unwrap().connected {
        rm(&prev_file(), &mut files, &mut bytes);
    }
    // فایل‌های موقتِ جلسه‌ها در %TEMP% (کانفیگ‌ها حاوی رمزِ سرورند!)
    let me = std::process::id();
    let tmp = std::env::temp_dir();
    if let Ok(rd) = std::fs::read_dir(&tmp) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let is_boost_recovery = name.starts_with("shabgard_boost_") && name.ends_with(".state.json");
            let ours_tmp = ((name.starts_with("shabgard_") && name.ends_with(".json")) && !is_boost_recovery)
                || name.starts_with("sbtest_")
                || name.starts_with("sbmulti_")
                || name.starts_with("wscan_");
            // فایل‌های جلسهٔ *فعلی* را نگه دار (اتصالِ زنده ممکن است بخواند)
            if ours_tmp && !name.contains(&me.to_string()) {
                rm(&e.path(), &mut files, &mut bytes);
            }
        }
    }
    log(format!("🧹 پاک‌سازیِ حریم خصوصی: {} فایل ({:.1} KB) حذف شد", files, bytes as f64 / 1024.0));
    (files, bytes)
}

// ───────────────────────── تست‌ها ─────────────────────────
// تستِ خودکارِ موتور: ساختِ کانفیگ با کانفیگ‌های نمونهٔ هر پروتکل و اعتبارسنجیِ
// خروجی با خودِ xray (`-test`). شبکه لازم نیست؛ اگر xray نبود فقط همان تست رد می‌شود.
#[cfg(test)]
mod tests {
    use super::*;

    const VLESS_REALITY: &str = "vless://11111111-2222-3333-4444-555555555555@203.0.113.10:443?type=tcp&security=reality&pbk=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA&sid=ab12&sni=www.example.com&fp=chrome&flow=xtls-rprx-vision#reality";
    const VLESS_WS_TLS: &str = "vless://11111111-2222-3333-4444-555555555555@203.0.113.11:443?type=ws&security=tls&sni=cdn.example.com&path=%2Fws&host=cdn.example.com#ws";
    const TROJAN_TCP: &str = "trojan://pass123@203.0.113.12:443?security=tls&sni=example.org&type=tcp#trojan";
    const SS: &str = "ss://YWVzLTI1Ni1nY206cGFzc3dvcmQ=@203.0.113.13:8388#ss";
    const HY2: &str = "hysteria2://pass@203.0.113.14:443?sni=example.net#hy2";
    const KCP: &str = "vless://11111111-2222-3333-4444-555555555555@203.0.113.15:443?type=kcp&security=none#kcp";

    fn build(link: &str, frag: bool) -> Value {
        build_config(link, 10808, frag, false, 0, false, &[]).expect("config built")
    }

    #[test]
    fn config_engine_matches_v2rayn_baseline() {
        for link in [VLESS_REALITY, VLESS_WS_TLS, TROJAN_TCP, SS] {
            let c = build(link, false);
            assert_eq!(c["dns"]["servers"][0], "https+local://1.1.1.1/dns-query");
            let so = &c["outbounds"][0]["streamSettings"]["sockopt"];
            assert_eq!(so["tcpNoDelay"], true);
            assert_eq!(so["domainStrategy"], "UseIPv4");
            assert!(so.get("tcpFastOpen").is_none(), "tcpFastOpen نباید باشد");
            assert!(so.get("happyEyeballs").is_none(), "happyEyeballs نباید باشد");
            assert_eq!(c["inbounds"][0]["sniffing"]["routeOnly"], true);
            assert_eq!(c["outbounds"][0]["mux"]["enabled"], false);
            assert!(c["outbounds"][0]["streamSettings"].get("finalmask").is_none());
            assert_eq!(c["outbounds"][0]["tag"], "proxy");
        }
    }

    #[test]
    fn tun_dns_uses_direct_bootstrap_and_tunneled_user_dns() {
        let c = build_tun_config_apps(VLESS_REALITY, false, false, &[], 0).expect("tun config built");
        assert_eq!(c["dns"]["servers"][0]["tag"], "bootstrap-dns");
        assert_eq!(c["dns"]["servers"][0]["server"], "1.1.1.1");
        assert_eq!(c["dns"]["servers"][0]["detour"], "direct");
        assert_eq!(c["dns"]["servers"][1]["tag"], "proxy-dns");
        assert_eq!(c["dns"]["servers"][1]["detour"], "proxy");
        assert_eq!(c["dns"]["final"], "proxy-dns");
        assert_eq!(c["route"]["default_domain_resolver"]["server"], "bootstrap-dns");
        assert_eq!(c["inbounds"][0]["mtu"], 1400);
    }

    #[test]
    fn imported_insecure_flags_never_disable_tls_verification() {
        let vless = "vless://11111111-2222-3333-4444-555555555555@203.0.113.10:443?security=tls&sni=example.com&insecure=1#tls";
        let cfg = build(vless, false);
        assert!(cfg["outbounds"][0]["streamSettings"]["tlsSettings"].get("allowInsecure").is_none());
        assert!(!needs_singbox(vless));

        let anytls = "anytls://pass@203.0.113.17:443?sni=example.net&insecure=1#anytls";
        let outbound = singbox_outbound(anytls).expect("anytls outbound");
        assert!(outbound["tls"].get("insecure").is_none());

        let hy2 = "hysteria2://pass@203.0.113.14:443?sni=example.net&allow_insecure=1#hy2";
        let outbound = singbox_outbound(hy2).expect("hy2 outbound");
        assert!(outbound["tls"].get("insecure").is_none());
    }

    #[test]
    fn fragment_only_where_supported() {
        for l in [VLESS_REALITY, VLESS_WS_TLS, TROJAN_TCP, SS] {
            assert!(frag_ok_for(l), "باید پشتیبانی شود: {l}");
        }
        for l in [HY2, KCP, "tuic://p@1.1.1.1:443#t", "wg://abc", "anytls://p@1.1.1.1:443#a"] {
            assert!(!frag_ok_for(l), "نباید پشتیبانی شود: {l}");
        }
        let c = build(VLESS_REALITY, true);
        assert_eq!(c["outbounds"][0]["streamSettings"]["finalmask"]["tcp"][0]["type"], "fragment");
    }

    #[test]
    fn unknown_speed_is_not_penalised() {
        assert_eq!(result_score(200, 0, 0), 200);          // اندازه‌گیری‌نشده
        assert!(result_score(200, 5, 0) > result_score(200, 0, 0)); // سرعتِ نزدیکِ صفر
        assert_eq!(result_score(200, 500, 10), 220);
    }

    #[test]
    fn generated_configs_pass_xray_test() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
        let xray = dir.join("xray.exe");
        if !xray.exists() {
            eprintln!("⚠️ xray.exe نیست — اعتبارسنجیِ کانفیگ رد شد");
            return;
        }
        for (i, link) in [VLESS_REALITY, VLESS_WS_TLS, TROJAN_TCP, SS].iter().enumerate() {
            for frag in [false, true] {
                let cfg = build(link, frag);
                let p = std::env::temp_dir().join(format!("shabgard_test_{i}_{frag}.json"));
                std::fs::write(&p, serde_json::to_vec(&cfg).unwrap()).unwrap();
                let out = Command::new(&xray).arg("-test").arg("-c").arg(&p)
                    .env("XRAY_LOCATION_ASSET", &dir).output().expect("اجرای xray");
                let txt = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
                let _ = std::fs::remove_file(&p);
                assert!(out.status.success(), "xray -test رد شد (frag={frag}): {link}\n{txt}");
            }
        }
    }

    // بایپسِ ایران نباید دامنه را با DNSِ محلی resolve کند: ISP برای سایت‌های بلاک‌شده
    // IPِ ایران می‌دهد و geoip:ir آن را «مستقیم» می‌کرد → سایتِ خارجی باز نمی‌شد.
    #[test]
    fn iran_bypass_never_resolves_domains() {
        let c = build_config(VLESS_REALITY, 10808, false, true, 0, false, &[]).expect("config built");
        assert_eq!(c["routing"]["domainStrategy"], "AsIs");
        let rules = c["routing"]["rules"].as_array().unwrap();
        assert!(rules.iter().any(|r| r["domain"].as_array()
            .map(|d| d.iter().any(|x| x == "domain:ir")).unwrap_or(false)),
            "قاعدهٔ دامنه‌های .ir نیست");
        assert!(!rules.iter().any(|r| r.get("process").is_some()),
            "قاعدهٔ process در پراکسیِ سیستم نباید باشد");
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
        let xray = dir.join("xray.exe");
        if xray.exists() {
            let p = std::env::temp_dir().join("shabgard_bypass_test.json");
            std::fs::write(&p, serde_json::to_vec(&c).unwrap()).unwrap();
            let out = Command::new(&xray).arg("-test").arg("-c").arg(&p)
                .env("XRAY_LOCATION_ASSET", &dir).output().expect("اجرای xray");
            let txt = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let _ = std::fs::remove_file(&p);
            assert!(out.status.success(), "xray -test رد شد (بایپس):\n{txt}");
        }
    }
}

// تستِ نیمهٔ sing-box (hy2/tuic/anytls) با `sing-box check` — شبکه لازم نیست.
#[cfg(test)]
mod tests_singbox {
    use super::*;

    const HY2: &str = "hysteria2://pass@203.0.113.14:443?sni=example.net#hy2";
    const TUIC: &str = "tuic://11111111-2222-3333-4444-555555555555:pass@203.0.113.16:443?congestion_control=bbr&alpn=h3&sni=example.net#tuic";
    const ANYTLS: &str = "anytls://pass@203.0.113.17:443?sni=example.net&insecure=1#anytls";

    #[test]
    fn singbox_configs_pass_check() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
        let exe = dir.join("sing-box.exe");
        if !exe.exists() {
            eprintln!("⚠️ sing-box.exe نیست — اعتبارسنجی رد شد");
            return;
        }
        for (i, link) in [HY2, TUIC, ANYTLS].iter().enumerate() {
            let cfg = build_singbox_proxy_config(link, 10809, 0, &[]).expect("sing-box config");
            let p = std::env::temp_dir().join(format!("shabgard_sb_test_{i}.json"));
            std::fs::write(&p, serde_json::to_vec(&cfg).unwrap()).unwrap();
            let out = Command::new(&exe).arg("check").arg("-c").arg(&p).output().expect("اجرای sing-box");
            let txt = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let _ = std::fs::remove_file(&p);
            assert!(out.status.success(), "sing-box check رد شد: {link}\n{txt}");
        }
    }

    // TUN: QUIC (UDP/443) بلاک نمی‌شود (بلاک کردنش تجربهٔ علی را کندتر کرد)،
    // قاعدهٔ geoip-ir نیست (برای هر اتصال دامنه را resolve می‌کرد) و find_process
    // فقط وقتی قاعدهٔ پروسه‌ای/زنجیرهٔ Fragment هست روشن می‌شود.
    #[test]
    fn vpeen_tun_config_is_valid() {
        let cfg = build_vpeen_tun_config(41234, true);
        let ob = &cfg["outbounds"][0];
        assert_eq!(ob["type"], "http");
        assert_eq!(ob["server_port"], 41234);
        // خود شبگرد باید مستقیم باشد (جلوگیری از حلقه)
        let rules = cfg["route"]["rules"].as_array().unwrap();
        assert!(rules.iter().any(|r| r["process_name"][0] == "shabgard.exe" && r["outbound"] == "direct"));
        let p = std::env::temp_dir().join("shabgard_vpeen_tun_test.json");
        std::fs::write(&p, serde_json::to_vec_pretty(&cfg).unwrap()).unwrap();
        let exe = bin("sing-box.exe");
        if exe.exists() {
            let out = Command::new(&exe).arg("check").arg("-c").arg(&p).output().expect("sing-box check");
            assert!(out.status.success(), "sing-box check failed: {}", String::from_utf8_lossy(&out.stderr));
        }
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn tun_keeps_quic_and_needs_no_geoip_resolve() {
        for game in [false, true] {
            let cfg = build_tun_config_apps(HY2, game, true, &[], 0).expect("tun config");
            let rules = cfg["route"]["rules"].as_array().unwrap();
            // هیچ قاعده‌ای UDP/443 را رد نمی‌کند → QUIC از تونل می‌رود
            assert!(!rules.iter().any(|r| r["action"] == "reject" && r["port"] == 443),
                "QUIC در TUN نباید بلاک شود (game={game})");
            // قاعدهٔ rule_set (geoip-ir) حذف شده: برای هر اتصال یک resolveِ اضافه بود
            assert!(!rules.iter().any(|r| !r["rule_set"].is_null()),
                "قاعدهٔ rule_set نباید بماند");
            assert!(cfg["route"]["rule_set"].is_null() ||
                cfg["route"]["rule_set"].as_array().map(|a| a.is_empty()).unwrap_or(false),
                "rule_setِ ریموت نباید باشد");
            // بدونِ قاعدهٔ پروسه‌ای، find_process خاموش است (هزینهٔ lookup برای هر اتصال)
            assert_eq!(cfg["route"]["find_process"], false, "find_process باید خاموش باشد");
            let direct = |d: &dyn Fn(&str) -> bool| rules.iter().any(|r|
                r["outbound"] == "direct" && r["domain_suffix"].as_array()
                    .map(|a| a.iter().any(|x| x.as_str().map(d).unwrap_or(false))).unwrap_or(false));
            assert!(direct(&|x| x == ".ir"), "قاعدهٔ مسیرِ direct برای .ir نیست");
            assert!(direct(&|x| x == ".digikala.com"), "دامنه‌های ایرانیِ .com در مسیر نیست");
            assert!(rules.iter().any(|r| r["outbound"] == "direct" && r["domain"].as_array()
                .map(|a| a.iter().any(|x| x == "digikala.com")).unwrap_or(false)),
                "قاعدهٔ domain برای دامنه‌های ایرانی نیست");
            // DNSِ همان دامنه‌ها هم محلی (وگرنه IPِ خارجی می‌آید و direct کند می‌شود)
            assert!(cfg["dns"]["rules"].as_array().unwrap().iter().any(|r|
                r["server"] == "local-dns" && r["domain"].as_array()
                    .map(|a| a.iter().any(|x| x == "digikala.com")).unwrap_or(false)),
                "DNSِ محلی برای دامنه‌های ایرانی نیست");
            assert!(cfg["dns"]["rules"].as_array().unwrap().iter().any(|r|
                r["server"] == "local-dns" && r["domain_suffix"].as_array()
                    .map(|a| a.iter().any(|x| x == ".ir")).unwrap_or(false)),
                "DNSِ محلی برای .ir نیست");
        }
        // زنجیرهٔ Fragment از روی نامِ پروسه مسیریابی می‌کند → find_process لازم است
        let chain = build_tun_config_apps(HY2, false, true, &[], 6000).expect("chain config");
        assert_eq!(chain["route"]["find_process"], true, "با زنجیرهٔ Fragment باید روشن باشد");
        // اعتبارسنجیِ واقعی با خودِ sing-box (شبکه لازم نیست)
        let cfg = build_tun_config_apps(HY2, false, true, &[], 0).expect("tun config");
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
        let exe = dir.join("sing-box.exe");
        if exe.exists() {
            let p = std::env::temp_dir().join("shabgard_tun_test.json");
            std::fs::write(&p, serde_json::to_vec(&cfg).unwrap()).unwrap();
            let out = Command::new(&exe).arg("check").arg("-c").arg(&p).output().expect("اجرای sing-box");
            let txt = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let _ = std::fs::remove_file(&p);
            assert!(out.status.success(), "sing-box check رد شد (TUN):\n{txt}");
        }
    }
}

// تستِ حسابداریِ بودجه و تبدیلِ بایت/زمان به KB/s
#[cfg(test)]
mod tests_budget {
    use super::*;

    #[test]
    fn budget_accounting() {
        let cap = TEST_BUDGET_MB * 1_048_576;
        TEST_BYTES.store(0, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(budget_left(), cap);
        assert_eq!(kbps_of(262_144, 1.0), 256);      // ۲۵۶KB در ۱ ثانیه
        assert_eq!(kbps_of(1, 0.02), 1);             // کفِ مخرج از تقسیم بر صفر جلوگیری می‌کند
        assert_eq!(speed_score(262_144, 0.3, false), 1);   // بدنهٔ نصفه = تهٔ لیست
        assert_eq!(speed_score(262_144, 1.0, true), 256);  // بدنهٔ کامل = سرعتِ واقعی
        TEST_BYTES.store(cap, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(budget_left(), 0);                // تمام‌شده، نه منفی
        TEST_BYTES.store(cap + 999, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(budget_left(), 0);
        TEST_BYTES.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}


// ── A/B ماسکِ ضد-DPI (قبل از هر تعویضِ باینری) ──
// همان کانفیگ، دو ماسک: fragment فعلی در برابر oob (fork پترنیها).
// اجرا (شبکهٔ واقعی لازم است):
//   SHABGARD_XRAY="...\xray.exe" SHABGARD_AB_LINKS=links.txt \
//   cargo test --release ab_mask_oob -- --ignored --nocapture
// هر خط: mask · OK/FAIL · میانهٔ تأخیر · نامِ سرور  → هم در stdout هم در ab_mask.log
#[cfg(test)]
mod tests_ab {
    use super::*;

    fn run(link: &str, mask: &str) -> Option<i32> {
        let (port, _) = free_ports();
        let mut cfg = build_config(link, port, true, false, 0, false, &[])?;
        if mask == "oob" {
            // oob باید آخرین ماسکِ TCP باشد؛ روی سوکت کار می‌کند و ادمین نمی‌خواهد
            cfg["outbounds"][0]["streamSettings"]["finalmask"]["tcp"] =
                serde_json::json!([{ "type": "oob", "settings": { "bytes": [0] } }]);
        }
        let tmp = std::env::temp_dir().join(format!("ab_{}_{mask}.json", std::process::id()));
        std::fs::write(&tmp, serde_json::to_vec(&cfg).ok()?).ok()?;
        let exe = std::env::var("SHABGARD_XRAY").map(PathBuf::from)
            .unwrap_or_else(|_| bin("xray.exe"));
        let mut c = Command::new(&exe).arg("run").arg("-c").arg(&tmp)
            .env("XRAY_LOCATION_ASSET", asset_dir())
            .creation_flags(NOWIN).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped())
            .spawn().ok()?;
        attach_core_log(&mut c);
        for _ in 0..60 { if port_up(port, 100) { break } std::thread::sleep(Duration::from_millis(100)); }
        let mut s = delay_samples_via_proxy(port, 3);
        let _ = c.kill(); let _ = c.wait(); let _ = std::fs::remove_file(&tmp);
        s.sort_unstable();
        s.get(s.len() / 2).copied()
    }

    #[test]
    #[ignore]
    fn ab_mask_oob() {
        let Ok(path) = std::env::var("SHABGARD_AB_LINKS") else {
            eprintln!("SHABGARD_AB_LINKS تنظیم نشده — تست رد شد");
            return;
        };
        let links: Vec<String> = std::fs::read_to_string(&path).unwrap_or_default()
            .lines().map(str::trim).filter(|l| l.contains("://"))
            .map(String::from).collect();
        if links.is_empty() { eprintln!("فایلی خالی است: {path}"); return; }
        let logp = app_data_dir().join("ab_mask.log");
        println!("# {} کانفیگ · xray={}", links.len(),
            std::env::var("SHABGARD_XRAY").unwrap_or_else(|_| "bundled".into()));
        for l in &links {
            for mask in ["fragment", "oob"] {
                let line = match run(l, mask) {
                    Some(ms) => format!("{mask}\tOK\t{ms}ms\t{}", remark_of(l)),
                    None => format!("{mask}\tFAIL\t-\t{}", remark_of(l)),
                };
                println!("{line}");
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&logp) {
                    use std::io::Write;
                    let _ = writeln!(f, "{line}");
                }
            }
        }
    }
}
