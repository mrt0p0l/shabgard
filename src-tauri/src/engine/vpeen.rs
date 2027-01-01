// ==========================================================================
//   VPeeN — شبکهٔ رایگانِ VeePN (همان شبکهٔ افزونهٔ مرورگر) برای کلِ سیستم
//   پورتِ Rust از هستهٔ SirBNL/VPeeN (MIT): بدونِ اکانت و ثبت‌نام.
//   جریان: گرفتنِ توکنِ مهمان → گرفتنِ فهرستِ سرورهای HTTPS با نام/رمزِ موقت
//   → پراکسیِ محلیِ HTTP روی 127.0.0.1 که هر اتصال را از تونلِ
//   `CONNECT-over-TLS` سرورِ VeePN رد می‌کند.
// ==========================================================================
use super::{app_data_dir, log};
use base64::Engine as _;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const APP_VERSION: &str = "5.0.2";
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36";
const DEVICE_NAME: &str = "Chrome 130";

const DEFAULT_DOMAINS: &[&str] = &[
    "https://antpeak.com",
    "https://hibchr.com",
    "https://hisball.com",
    "https://bitphox.com",
    "https://freloop.com",
    "https://tronlit.com",
    "https://tronyza.com",
];
const SERVERS_TTL_MS: u64 = 12 * 3600 * 1000;
const TOKEN_TTL_MS: u64 = 7 * 24 * 3600 * 1000;
const API_TIMEOUT: Duration = Duration::from_secs(12);
const MAX_API_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const DIAL_TIMEOUT: Duration = Duration::from_secs(9);
const MAX_ATTEMPTS: usize = 4;
const FAIL_COOLDOWN: Duration = Duration::from_secs(40);
const REFRESH_MIN_GAP: Duration = Duration::from_secs(15);
const MAX_ACTIVE_CLIENTS: usize = 64;
const MAX_PROXY_BODY_BYTES: usize = 8 * 1024 * 1024;
const MAX_TOTAL_PROXY_BODY_BYTES: usize = 64 * 1024 * 1024;

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// ─────────────────────────── state (udid / token / cache) ───────────────────
struct Api {
    path: PathBuf,
    state: Mutex<Value>,
    state_epoch: u64,
}

fn state_file_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn state_epoch() -> &'static AtomicU64 {
    static EPOCH: OnceLock<AtomicU64> = OnceLock::new();
    EPOCH.get_or_init(|| AtomicU64::new(0))
}

fn read_state_file(path: &PathBuf) -> Value {
    // The local state contains a token and a small server cache. A corrupted or
    // unexpectedly large file must not cause an unbounded allocation at startup.
    let Ok(meta) = std::fs::metadata(path) else { return json!({}) };
    if !meta.is_file() || meta.len() > MAX_API_RESPONSE_BYTES as u64 {
        log("⚠️ فایل وضعیت VPeeN نامعتبر یا بیش از حد بزرگ است؛ از کش خالی استفاده می‌شود");
        return json!({});
    }
    let Ok(bytes) = std::fs::read(path) else { return json!({}) };
    let Ok(mut data) = serde_json::from_slice::<Value>(&bytes) else { return json!({}) };
    if !data.is_object() { data = json!({}); }
    data
}

impl Api {
    fn load() -> Api {
        let path = app_data_dir().join("vpeen-state.json");
        let _io_guard = state_file_lock().lock().unwrap_or_else(|e| e.into_inner());
        let epoch = state_epoch().load(Ordering::Acquire);
        let data = read_state_file(&path);
        Api { path, state: Mutex::new(data), state_epoch: epoch }
    }

    fn get(&self, key: &str) -> Value {
        self.state.lock().unwrap().get(key).cloned().unwrap_or(Value::Null)
    }

    fn set(&self, key: &str, val: Value) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if !g.is_object() { *g = json!({}); }
        g[key] = val.clone();

        // Multiple API operations may each hold an Api snapshot. Serialize all
        // disk updates and merge into the latest file so a stale cache cannot
        // overwrite a token/server list written by another operation.
        let _io_guard = state_file_lock().lock().unwrap_or_else(|e| e.into_inner());
        if self.state_epoch != state_epoch().load(Ordering::Acquire) {
            log("ℹ️ ذخیرهٔ VPeeN پس از پاک‌سازی حریم خصوصی نادیده گرفته شد");
            return;
        }
        let mut latest = read_state_file(&self.path);
        if !latest.is_object() { latest = g.clone(); }
        if let (Some(dst), Some(src)) = (latest.as_object_mut(), g.as_object()) {
            for (name, value) in src {
                dst.entry(name.clone()).or_insert_with(|| value.clone());
            }
        }
        latest[key] = val;
        let tmp = self.path.with_extension("json.tmp");
        let persisted = serde_json::to_vec_pretty(&latest)
            .ok()
            .and_then(|bytes| std::fs::write(&tmp, bytes).ok())
            .is_some()
            && super::replace_file_atomically(&tmp, &self.path);
        if persisted {
            *g = latest;
        } else {
            let _ = std::fs::remove_file(&tmp);
            log("⚠️ ذخیرهٔ وضعیت VPeeN روی دیسک ناموفق بود؛ اطلاعات فعلی فقط تا زمان بسته‌شدن برنامه در حافظه می‌ماند");
        }
    }

    fn udid(&self) -> String {
        if let Some(s) = self.get("udid").as_str() {
            if !s.is_empty() {
                return s.to_string();
            }
        }
        use rand_core::RngCore;
        let mut b = [0u8; 16];
        rand_core::OsRng.fill_bytes(&mut b);
        b[6] = (b[6] & 0x0f) | 0x40;
        b[8] = (b[8] & 0x3f) | 0x80;
        let h: Vec<String> = b.iter().map(|x| format!("{x:02x}")).collect();
        let s = format!(
            "{}-{}-{}-{}-{}",
            h[0..4].join(""),
            h[4..6].join(""),
            h[6..8].join(""),
            h[8..10].join(""),
            h[10..16].join("")
        );
        self.set("udid", json!(s));
        s
    }

    // The Bearer token is sent to these API hosts. Do not fetch unsigned fallback
    // hostnames from public buckets: a compromised bucket could redirect credentials
    // to an attacker-controlled HTTPS domain. Host rotation must be reviewed and
    // shipped as a source change (or later authenticated with a pinned signature).
    fn domains(&self) -> Vec<String> {
        DEFAULT_DOMAINS.iter()
            .filter(|host| valid_domain(host))
            .map(|host| (*host).to_string())
            .collect()
    }

    // ── token ──────────────────────────────────────────────────────────────
    fn ensure_token(&self, force: bool) -> Result<String, String> {
        let tok = self.get("token");
        if !force {
            if let Some(acc) = tok.get("access").and_then(|v| v.as_str()) {
                let at = tok.get("fetched_at").and_then(|v| v.as_u64()).unwrap_or(0);
                if !acc.is_empty() && now_ms().saturating_sub(at) < TOKEN_TTL_MS {
                    return Ok(acc.to_string());
                }
            }
        }
        let tz = std::env::var("TZ").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "UTC".into());
        let body = json!({
            "udid": self.udid(),
            "appVersion": APP_VERSION,
            "platform": "chrome",
            "platformVersion": UA,
            "timeZone": tz,
            "deviceName": DEVICE_NAME
        });
        let domains = self.domains();
        let mut last = String::from("unknown");
        for attempt in 0..domains.len().min(10) {
            let url = format!("{}/v3/launch/", domains[attempt % domains.len()].trim_end_matches('/'));
            match http_json(&url, "POST", Some(&body), None) {
                Ok((status, val)) => {
                    if status == 200 {
                        if let Some(acc) = val.get("access").and_then(|v| v.as_str()) {
                            if !acc.is_empty() {
                                self.set("token", json!({ "access": acc, "fetched_at": now_ms() }));
                                return Ok(acc.to_string());
                            }
                        }
                        last = format!("launch payload without token ({url})");
                    } else if status == 429 || status >= 500 {
                        last = format!("HTTP {status} from launch");
                        std::thread::sleep(Duration::from_millis(700));
                    } else {
                        last = format!("HTTP {status}: {}", msg_of(&val));
                        break;
                    }
                }
                Err(e) => { last = format!("{url}: {e}"); }
            }
        }
        Err(format!("getting VeePN token failed ({last})"))
    }

    fn request(&self, path: &str, method: &str, body: Option<&Value>) -> Result<Value, String> {
        let domains = self.domains();
        if domains.is_empty() {
            return Err("no trusted VPeeN API hosts are configured".into());
        }
        let attempts = domains.len().min(10);
        let mut token_refreshed = false;
        let mut last = String::from("unknown");
        for attempt in 0..attempts {
            let token = self.ensure_token(token_refreshed)?;
            let base = domains[attempt % domains.len()].trim_end_matches('/');
            let url = format!("{base}{path}");
            match http_json(&url, method, body, Some(&token)) {
                Ok((status, val)) => {
                    if (200..300).contains(&status) {
                        return Ok(val);
                    }
                    if (status == 401 || status == 403) && !token_refreshed {
                        token_refreshed = true;
                        continue;
                    }
                    if status == 429 || status >= 500 {
                        last = format!("HTTP {status} from {base}");
                        std::thread::sleep(Duration::from_millis(700));
                        continue;
                    }
                    return Err(format!("HTTP {status}: {}", msg_of(&val)));
                }
                Err(e) => { last = format!("{base}: {e}"); }
            }
        }
        Err(format!("VeePN API failed ({last})"))
    }

    // ── region / servers ───────────────────────────────────────────────────
    fn optimal_region(&self) -> String {
        if let Ok(v) = self.request("/v3/location/optimal/", "GET", None) {
            let pt = v.get("proxyType").and_then(|x| x.as_u64()).unwrap_or(0);
            if pt == 0 {
                if let Some(r) = v.get("region").and_then(|x| x.as_str()) {
                    if !r.is_empty() {
                        return r.to_string();
                    }
                }
            }
        }
        "nl".to_string()
    }

    fn server_list(&self, region: &str, force: bool) -> Result<Vec<Srv>, String> {
        if !force {
            if let Some(c) = self.get("servers_cache").get(region) {
                let at = c.get("fetched_at").and_then(|v| v.as_u64()).unwrap_or(0);
                if now_ms().saturating_sub(at) < SERVERS_TTL_MS {
                    let v = parse_servers(c.get("servers"));
                    if !v.is_empty() {
                        return Ok(v);
                    }
                }
            }
        }
        let body = json!({ "protocol": "https", "region": region, "type": 0 });
        let payload = self.request("/v3/server/list/", "POST", Some(&body))?;
        let servers = parse_servers(Some(&payload));
        if servers.is_empty() {
            return Err(format!("No VeePN servers returned for region '{region}'"));
        }
        // کش را به‌روز کن (بقیهٔ منطقه‌ها حفظ می‌شوند)
        let mut cache = self.get("servers_cache");
        if !cache.is_object() {
            cache = json!({});
        }
        cache[region] = json!({
            "fetched_at": now_ms(),
            "servers": servers.iter().map(|s| json!({
                "addresses": s.addresses, "port": s.port,
                "username": s.username, "password": s.password
            })).collect::<Vec<_>>()
        });
        self.set("servers_cache", cache);
        Ok(servers)
    }
}

// ─────────────────────────── free locations (سرورهای قابل انتخاب) ──────────
#[derive(Clone, Debug, Serialize)]
pub struct Loc {
    pub region: String,
    pub city: String,
    pub country: String,
    pub cc: String,
}

impl Api {
    fn fetch_locations(&self) -> Result<Vec<Loc>, String> {
        let payload = self.request("/v3/location/extension/", "GET", None)?;
        let arr = payload.get("locations").and_then(|x| x.as_array()).cloned().unwrap_or_default();
        let mut out: Vec<Loc> = Vec::new();
        for l in &arr {
            if l.get("proxyType").and_then(|x| x.as_u64()).unwrap_or(1) != 0 {
                continue;
            }
            let region = l.get("region").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            if region.is_empty() || out.iter().any(|x| x.region == region) {
                continue;
            }
            let cc = l.get("countryCode").and_then(|x| x.as_str()).unwrap_or("").trim().to_ascii_uppercase();
            let city = l.get("name").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            let mut country = l.get("country").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            if country.is_empty() {
                if let Some(ph) = l.get("phrases").and_then(|x| x.as_array()) {
                    if let Some(s) = ph.get(1).and_then(|x| x.as_str()) {
                        country = s.to_string();
                    }
                }
            }
            if country.is_empty() {
                country = cc.clone();
            }
            out.push(Loc { region, city, country, cc });
        }
        out.sort_by(|a, b| a.region.cmp(&b.region));
        if out.is_empty() {
            return Err("No free VeePN locations available".into());
        }
        self.set("locations_cache", json!({ "fetched_at": now_ms(), "items": out }));
        Ok(out)
    }

    fn locations(&self, force: bool) -> Result<Vec<Loc>, String> {
        let c = self.get("locations_cache");
        if !force {
            let at = c.get("fetched_at").and_then(|v| v.as_u64()).unwrap_or(0);
            if now_ms().saturating_sub(at) < SERVERS_TTL_MS {
                if let Some(arr) = c.get("items").and_then(|v| v.as_array()) {
                    let items: Vec<Loc> = arr.iter().filter_map(|x| {
                        let region = x.get("region")?.as_str()?.to_string();
                        if region.is_empty() { return None; }
                        Some(Loc {
                            region,
                            city: x.get("city").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            country: x.get("country").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            cc: x.get("cc").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        })
                    }).collect();
                    if !items.is_empty() {
                        return Ok(items);
                    }
                }
            }
        }
        self.fetch_locations()
    }
}

/// پاک‌سازیِ دادهٔ ماندگار VPeeN و بی‌اعتبارکردنِ هر snapshot قدیمیِ درحال اجرا.
/// این مانع می‌شود یک درخواستِ هم‌زمان، token/cache را بلافاصله بعد از Privacy Wipe دوباره بنویسد.
pub fn wipe_state_file() -> (u32, u64) {
    let _io_guard = state_file_lock().lock().unwrap_or_else(|e| e.into_inner());
    state_epoch().fetch_add(1, Ordering::AcqRel);
    let base = app_data_dir().join("vpeen-state.json");
    let mut count = 0u32;
    let mut bytes = 0u64;
    for path in [base.clone(), base.with_extension("json.tmp")] {
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.is_file() {
                let size = meta.len();
                if std::fs::remove_file(&path).is_ok() {
                    count += 1;
                    bytes = bytes.saturating_add(size);
                }
            }
        }
    }
    (count, bytes)
}

/// فهرستِ منطقه‌های رایگان / سرورهای قابل انتخاب (کش‌شده).
pub fn locations(force: bool) -> Result<Vec<Loc>, String> {
    Api::load().locations(force)
}

fn valid_domain(u: &str) -> bool {
    if !u.starts_with("https://") || u.len() > 160 || u.len() < 12 {
        return false;
    }
    let Ok(parsed) = url::Url::parse(u) else { return false };
    if parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
        || parsed.path() != "/"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return false;
    }
    let Some(host) = parsed.host_str() else { return false };
    if host.parse::<std::net::IpAddr>().is_ok() || !host.is_ascii() || !host.contains('.') {
        return false;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

// Server entries returned by the VeePN API may use either a DNS name or a
// literal public IP. Reject local/reserved destinations so a compromised API
// response cannot make the local proxy dial loopback, LAN, or metadata hosts.
fn is_public_server_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            !(a == 0
                || a == 10
                || (a == 100 && (64..=127).contains(&b))
                || a == 127
                || (a == 169 && b == 254)
                || (a == 172 && (16..=31).contains(&b))
                || (a == 192 && b == 0 && c == 0)
                || (a == 192 && b == 0 && c == 2)
                || (a == 192 && b == 88 && c == 99)
                || (a == 192 && b == 168)
                || (a == 198 && (b == 18 || b == 19))
                || (a == 198 && b == 51 && c == 100)
                || (a == 203 && b == 0 && c == 113)
                || a >= 224)
        }
        IpAddr::V6(ip) => {
            let seg = ip.segments();
            // Only global-unicast 2000::/3 addresses are accepted. Exclude
            // IETF protocol assignments, documentation and deprecated 6to4.
            (seg[0] & 0xe000) == 0x2000
                && !(seg[0] == 0x2001 && seg[1] <= 0x01ff)
                && !(seg[0] == 0x2001 && seg[1] == 0x0db8)
                && seg[0] != 0x2002
        }
    }
}

fn valid_server_address(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 || host.bytes().any(|b| b.is_ascii_whitespace()) {
        return false;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        return is_public_server_ip(ip);
    }
    valid_domain(&format!("https://{host}"))
}

fn tls_server_name(host: &str) -> Result<rustls::pki_types::ServerName<'static>, String> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(rustls::pki_types::ServerName::IpAddress(ip.into()));
    }
    rustls::pki_types::ServerName::try_from(host.to_string())
        .map_err(|e| format!("invalid TLS server name '{host}': {e}"))
}

fn msg_of(v: &Value) -> String {
    if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
        return m.to_string();
    }
    let s = v.to_string();
    s.chars().take(160).collect()
}

pub fn response_json_limited(response: ureq::Response, max_bytes: usize) -> Result<Value, String> {
    let mut reader = response.into_reader().take(max_bytes as u64 + 1);
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).map_err(|e| format!("reading API response: {e}"))?;
    if bytes.len() > max_bytes {
        return Err(format!("API response exceeds {max_bytes} bytes"));
    }
    serde_json::from_slice(&bytes).map_err(|e| format!("invalid API JSON: {e}"))
}

fn http_json(url: &str, method: &str, body: Option<&Value>, bearer: Option<&str>) -> Result<(u16, Value), String> {
    let agent = ureq::AgentBuilder::new().timeout(API_TIMEOUT).build();
    let mut req = if method == "POST" { agent.post(url) } else { agent.get(url) };
    req = req.set("Accept", "application/json").set("User-Agent", UA);
    if let Some(t) = bearer {
        req = req.set("Authorization", &format!("Bearer {t}"));
    }
    let res = match body {
        Some(b) => req.set("Content-Type", "application/json").send_json(b.clone()),
        None => req.call(),
    };
    match res {
        Ok(r) => {
            let st = r.status();
            let v = response_json_limited(r, MAX_API_RESPONSE_BYTES)?;
            Ok((st, v))
        }
        Err(ureq::Error::Status(code, r)) => {
            let v = response_json_limited(r, MAX_API_RESPONSE_BYTES).unwrap_or(Value::Null);
            Ok((code, v))
        }
        Err(e) => Err(e.to_string()),
    }
}

#[derive(Clone, Debug)]
struct Srv {
    addresses: Vec<String>,
    port: u16,
    username: String,
    password: String,
}

fn parse_servers(v: Option<&Value>) -> Vec<Srv> {
    let Some(arr) = v.and_then(|x| x.as_array()) else { return Vec::new() };
    let mut out = Vec::new();
    for it in arr.iter().take(200) {
        let addresses: Vec<String> = it
            .get("addresses")
            .and_then(|a| a.as_array())
            .map(|a| a.iter()
                .filter_map(|x| x.as_str())
                .map(str::trim)
                .filter(|host| valid_server_address(host))
                .take(4)
                .map(str::to_string)
                .collect())
            .unwrap_or_default();
        let Some(port_raw) = it.get("port").and_then(|p| p.as_u64()) else { continue };
        if !(1..=u16::MAX as u64).contains(&port_raw) || addresses.is_empty() {
            continue;
        }
        let username = it.get("username").and_then(|x| x.as_str()).unwrap_or("");
        let password = it.get("password").and_then(|x| x.as_str()).unwrap_or("");
        if username.is_empty() || password.is_empty() || username.len() > 512 || password.len() > 512 {
            continue;
        }
        out.push(Srv {
            addresses,
            port: port_raw as u16,
            username: username.to_string(),
            password: password.to_string(),
        });
    }
    out
}

// ─────────────────────────── runtime shared by handlers ─────────────────────
struct Rt {
    api: Api,
    region: String,
    servers: Mutex<Vec<Srv>>,
    cooldown: Mutex<HashMap<usize, Instant>>,
    rr: AtomicUsize,
    last_refresh: Mutex<Option<Instant>>,
    stop: AtomicBool,
    active_clients: AtomicUsize,
    body_bytes_in_use: AtomicUsize,
}

static CUR: OnceLock<Mutex<Option<Arc<Rt>>>> = OnceLock::new();

fn cur() -> &'static Mutex<Option<Arc<Rt>>> {
    CUR.get_or_init(|| Mutex::new(None))
}

/// پراکسیِ VPeeN را خاموش کن (اگر روشن است).
pub fn stop() {
    if let Some(g) = CUR.get() {
        if let Some(rt) = g.lock().unwrap().take() {
            rt.stop.store(true, Ordering::SeqCst);
        }
    }
}

fn pick_server(rt: &Rt) -> Option<usize> {
    let n = rt.servers.lock().unwrap().len();
    if n == 0 {
        return None;
    }
    let start = rt.rr.fetch_add(1, Ordering::SeqCst) % n;
    let now = Instant::now();
    let mut cd = rt.cooldown.lock().unwrap();
    for k in 0..n {
        let i = (start + k) % n;
        if cd.get(&i).map(|t| *t <= now).unwrap_or(true) {
            return Some(i);
        }
    }
    // همه در کول‌داون‌اند → کول‌داون را پاک کن و از همان‌جا امتحان کن
    cd.clear();
    Some(start)
}

fn mark_fail(rt: &Rt, idx: usize) {
    rt.cooldown.lock().unwrap().insert(idx, Instant::now() + FAIL_COOLDOWN);
}

fn maybe_refresh(rt: &Rt) {
    {
        let mut lr = rt.last_refresh.lock().unwrap();
        if let Some(t) = *lr {
            if t.elapsed() < REFRESH_MIN_GAP {
                return;
            }
        }
        *lr = Some(Instant::now());
    }
    match rt.api.server_list(&rt.region, true) {
        Ok(list) => {
            let n = list.len();
            *rt.servers.lock().unwrap() = list;
            rt.cooldown.lock().unwrap().clear();
            log(format!("VPeeN: فهرستِ سرورها تازه شد ({n} سرور)"));
        }
        Err(e) => log(format!("VPeeN: تازه‌سازیِ سرورها نشد: {e}")),
    }
}

// ─────────────────────────── TLS + upstream CONNECT ─────────────────────────
type Tls = rustls::StreamOwned<rustls::ClientConnection, TcpStream>;

struct DialErr {
    status: Option<u16>,
    msg: String,
}

impl DialErr {
    fn new(msg: impl Into<String>) -> DialErr {
        DialErr { status: None, msg: msg.into() }
    }
}

fn tls_config() -> Arc<rustls::ClientConfig> {
    static CFG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    CFG.get_or_init(|| {
        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("tls versions")
            .with_root_certificates(roots)
            .with_no_client_auth();
        Arc::new(cfg)
    })
    .clone()
}

fn tcp_connect(host: &str, port: u16, timeout: Duration) -> Result<TcpStream, String> {
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("DNS {host}: {e}"))?
        .filter(|addr| is_public_server_ip(addr.ip()))
        .collect();
    if addrs.is_empty() {
        return Err(format!("no public address for {host}"));
    }
    let mut last = String::from("connect failed");
    for sa in addrs.into_iter().take(4) {
        match TcpStream::connect_timeout(&sa, timeout) {
            Ok(s) => return Ok(s),
            Err(e) => last = e.to_string(),
        }
    }
    Err(last)
}

fn read_http_line<S: Read>(s: &mut S) -> io::Result<String> {
    const MAX_LINE_BYTES: usize = 8192;
    let mut out: Vec<u8> = Vec::with_capacity(64);
    let mut b = [0u8; 1];
    loop {
        let n = s.read(&mut b)?;
        if n == 0 {
            if out.is_empty() {
                return Ok(String::new());
            }
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "incomplete HTTP line"));
        }
        out.push(b[0]);
        if out.ends_with(b"\r\n") {
            return Ok(String::from_utf8_lossy(&out).into_owned());
        }
        if out.len() >= MAX_LINE_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "HTTP line too long"));
        }
    }
}

fn parse_http_status_line(line: &str) -> Option<u16> {
    let mut parts = line.split_whitespace();
    let version = parts.next()?;
    if version != "HTTP/1.0" && version != "HTTP/1.1" {
        return None;
    }
    let code = parts.next()?.parse::<u16>().ok()?;
    if !(100..=599).contains(&code) {
        return None;
    }
    Some(code)
}

/// اتصالِ TLS به یک سرورِ VeePN و باز کردنِ تونل به مقصد با `CONNECT`.
fn dial_server(srv: &Srv, target_host: &str, target_port: u16) -> Result<Tls, DialErr> {
    let mut last = DialErr::new("no address");
    let mut stream: Option<(TcpStream, String)> = None;
    for host in srv.addresses.iter().take(4) {
        match tcp_connect(host, srv.port, DIAL_TIMEOUT) {
            Ok(s) => {
                stream = Some((s, host.clone()));
                break;
            }
            Err(e) => last = DialErr::new(e),
        }
    }
    let Some((tcp, sni)) = stream else { return Err(last) };
    let _ = tcp.set_nodelay(true);
    let _ = tcp.set_read_timeout(Some(DIAL_TIMEOUT));
    let _ = tcp.set_write_timeout(Some(DIAL_TIMEOUT));
    let name = match tls_server_name(&sni) {
        Ok(n) => n,
        Err(e) => return Err(DialErr::new(e)),
    };
    let conn = match rustls::ClientConnection::new(tls_config(), name) {
        Ok(c) => c,
        Err(e) => return Err(DialErr::new(format!("tls init: {e}"))),
    };
    let mut tls = rustls::StreamOwned::new(conn, tcp);

    let host_fmt = if target_host.contains(':') && !target_host.starts_with('[') {
        format!("[{target_host}]")
    } else {
        target_host.to_string()
    };
    let auth = base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", srv.username, srv.password));
    let req = format!(
        "CONNECT {host_fmt}:{target_port} HTTP/1.1\r\nHost: {host_fmt}:{target_port}\r\nProxy-Authorization: Basic {auth}\r\nUser-Agent: {UA}\r\nProxy-Connection: keep-alive\r\n\r\n"
    );
    if let Err(e) = tls.write_all(req.as_bytes()).and_then(|_| tls.flush()) {
        return Err(DialErr::new(format!("upstream write: {e}")));
    }
    let status_line = match read_http_line(&mut tls) {
        Ok(l) => l,
        Err(e) => return Err(DialErr::new(format!("upstream read: {e}"))),
    };
    let code = parse_http_status_line(&status_line);
    if code.is_none() {
        return Err(DialErr::new(format!("invalid upstream HTTP status line: {}", status_line.trim())));
    }

    // Consume a complete, bounded header block. Treat early EOF or an oversized
    // response as a failed CONNECT instead of silently accepting a partial reply.
    let mut header_bytes = 0usize;
    let mut header_lines = 0usize;
    let mut header_complete = false;
    loop {
        let line = match read_http_line(&mut tls) {
            Ok(line) => line,
            Err(e) => return Err(DialErr::new(format!("upstream response headers: {e}"))),
        };
        if line.is_empty() {
            break;
        }
        header_bytes = header_bytes.saturating_add(line.len());
        header_lines += 1;
        if header_bytes > 64 * 1024 || header_lines > 128 {
            return Err(DialErr::new("upstream response headers too large"));
        }
        if line == "\r\n" {
            header_complete = true;
            break;
        }
    }
    if !header_complete {
        return Err(DialErr::new("upstream CONNECT response ended before header terminator"));
    }
    if code == Some(200) {
        let _ = tls.sock.set_read_timeout(None);
        let _ = tls.sock.set_write_timeout(None);
        return Ok(tls);
    }
    Err(DialErr {
        status: code,
        msg: format!("upstream CONNECT failed: {}", status_line.trim()),
    })
}

fn open_tunnel(rt: &Rt, host: &str, port: u16) -> Result<Tls, DialErr> {
    let mut last = DialErr::new("No upstream servers available");
    for _ in 0..MAX_ATTEMPTS {
        let Some(idx) = pick_server(rt) else { break };
        let Some(srv) = rt.servers.lock().unwrap().get(idx).cloned() else { break };
        match dial_server(&srv, host, port) {
            Ok(tls) => return Ok(tls),
            Err(e) => {
                mark_fail(rt, idx);
                let status = e.status;
                last = e;
                if matches!(status, Some(401) | Some(403)) {
                    maybe_refresh(rt);
                } else if status == Some(429) {
                    std::thread::sleep(Duration::from_millis(300));
                }
            }
        }
    }
    Err(last)
}

// ─────────────────────────── local HTTP proxy ───────────────────────────────
/// یک دست‌دهیِ واقعیِ TLS به سرورِ VeePN — اگر سرور از این نت در دسترس باشد true.
fn tls_probe(host: &str, port: u16, timeout: Duration) -> bool {
    tls_ping(host, port, timeout).is_some()
}

/// زمانِ دست‌دهیِ TLS (میلی‌ثانیه) — پینگِ واقعیِ سرور؛ None یعنی در دسترس نیست.
fn tls_ping(host: &str, port: u16, timeout: Duration) -> Option<u32> {
    let t0 = Instant::now();
    let tcp = tcp_connect(host, port, timeout).ok()?;
    let _ = tcp.set_read_timeout(Some(timeout));
    let _ = tcp.set_write_timeout(Some(timeout));
    let name = tls_server_name(host).ok()?;
    let mut conn = rustls::ClientConnection::new(tls_config(), name).ok()?;
    conn.complete_io(&mut { tcp }).ok()?;
    Some(t0.elapsed().as_millis().min(u32::MAX as u128) as u32)
}

/// پینگِ هر منطقه: دست‌دهیِ TLS به سرورهای همان منطقه (اولین سرورِ در دسترس).
/// خروجی: (region, ms) — ms منفی یعنی از این نت در دسترس نیست.
pub fn ping_regions(regions: Vec<String>) -> Vec<(String, i64)> {
    let mut list: Vec<String> = Vec::new();
    for r in regions {
        let r = r.trim().to_string();
        if !r.is_empty() && !list.contains(&r) && list.len() < 40 {
            list.push(r);
        }
    }
    let mut handles: Vec<std::thread::JoinHandle<(String, i64)>> = Vec::new();
    for reg in list {
        handles.push(std::thread::spawn(move || {
            let api = Api::load();
            let Ok(servers) = api.server_list(&reg, false) else {
                return (reg, -1);
            };
            let mut best: i64 = -1;
            // حداکثر ۲ سرورِ اول (هر کدام اولین آدرس) — سریع و کافی
            for s in servers.iter().take(2) {
                let host = s.addresses.first().cloned().unwrap_or_default();
                if host.is_empty() {
                    continue;
                }
                if let Some(ms) = tls_ping(&host, s.port, Duration::from_millis(4500)) {
                    let ms = ms as i64;
                    if best < 0 || ms < best {
                        best = ms;
                    }
                    if best < 900 {
                        break;
                    }
                }
            }
            (reg, best)
        }));
    }
    let mut out: Vec<(String, i64)> = Vec::new();
    for h in handles {
        match h.join() {
            Ok(v) => out.push(v),
            Err(_) => {}
        }
    }
    out
}

// منطقه‌های رایگان؛ اگر منطقهٔ خودکار از این نت در دسترس نبود، بعدی امتحان می‌شود
const FALLBACK_REGIONS: &[&str] = &["fr-prs", "gb-lnd", "us-va", "us-or", "sg", "ru-spb", "nl"];

fn pick_region(api: &Api, preferred: &str) -> (String, Vec<Srv>) {
    let mut regions: Vec<String> = vec![preferred.to_string()];
    for r in FALLBACK_REGIONS {
        if *r != preferred {
            regions.push(r.to_string());
        }
    }
    let mut last: Option<(String, Vec<Srv>)> = None;
    for reg in &regions {
        let Ok(servers) = api.server_list(reg, false) else { continue };
        let mut reachable: Vec<Srv> = Vec::new();
        // فقط سرورهای واقعاً در دسترس جلو می‌آیند (بعضی منطقه‌ها از بعضی نت‌ها بسته‌اند)
        for s in &servers {
            let host = s.addresses.first().cloned().unwrap_or_default();
            if !host.is_empty() && tls_probe(&host, s.port, Duration::from_secs(3)) {
                reachable.push(s.clone());
            }
            if reachable.len() >= 2 {
                break;
            }
        }
        if !reachable.is_empty() {
            let mut all = reachable;
            for s in servers {
                if !all.iter().any(|x| x.addresses == s.addresses && x.port == s.port) {
                    all.push(s);
                }
            }
            return (reg.clone(), all);
        }
        if last.is_none() {
            last = Some((reg.clone(), servers));
        }
    }
    last.unwrap_or((preferred.to_string(), Vec::new()))
}

pub fn start() -> Result<u16, String> {
    start_region(None)
}

/// شروعِ پراکسیِ VPeeN. اگر region داده شود، فقط از سرورهای همان منطقه استفاده می‌شود.
pub fn start_region(region: Option<&str>) -> Result<u16, String> {
    stop();
    let api = Api::load();
    let (region, servers) = match region.map(|r| r.trim().to_string()).filter(|r| !r.is_empty()) {
        Some(want) => {
            let list = api.server_list(&want, false)?;
            if list.is_empty() {
                return Err(format!("VPeeN: سروری برای منطقهٔ {want} نیست"));
            }
            // بررسیِ سریعِ در دسترس بودن از این نت (اولین سرور قابل دسترس کافی است)
            let mut hit = false;
            for s in list.iter().take(4) {
                let host = s.addresses.first().cloned().unwrap_or_default();
                if host.is_empty() {
                    continue;
                }
                if tls_probe(&host, s.port, Duration::from_secs(3)) {
                    hit = true;
                    break;
                }
            }
            if !hit {
                log(format!("VPeeN: منطقهٔ {want} از این نت در دسترس نیست"));
                return Err("این سرور از نتِ تو در دسترس نیست — سرورِ دیگری انتخاب کن".into());
            }
            (want, list)
        }
        None => {
            let preferred = api.optimal_region();
            pick_region(&api, &preferred)
        }
    };
    if servers.is_empty() {
        return Err("VPeeN: سروری از هیچ منطقه‌ای در دسترس نیست".into());
    }
    log(format!("VPeeN: منطقهٔ {} با {} سرور انتخاب شد", region, servers.len()));

    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("VPeeN bind: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;

    let rt = Arc::new(Rt {
        api,
        region,
        servers: Mutex::new(servers),
        cooldown: Mutex::new(HashMap::new()),
        rr: AtomicUsize::new(0),
        last_refresh: Mutex::new(None),
        stop: AtomicBool::new(false),
        active_clients: AtomicUsize::new(0),
        body_bytes_in_use: AtomicUsize::new(0),
    });
    *cur().lock().unwrap() = Some(rt.clone());

    std::thread::spawn(move || accept_loop(listener, rt));
    Ok(port)
}

struct ClientGuard(Arc<Rt>);

impl Drop for ClientGuard {
    fn drop(&mut self) {
        self.0.active_clients.fetch_sub(1, Ordering::AcqRel);
    }
}

fn try_acquire_client_slot(active: &AtomicUsize) -> bool {
    let mut current = active.load(Ordering::Acquire);
    loop {
        if current >= MAX_ACTIVE_CLIENTS {
            return false;
        }
        match active.compare_exchange_weak(
            current,
            current + 1,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => return true,
            Err(actual) => current = actual,
        }
    }
}

fn accept_loop(listener: TcpListener, rt: Arc<Rt>) {
    loop {
        if rt.stop.load(Ordering::SeqCst) {
            break;
        }
        match listener.accept() {
            Ok((mut client, _)) => {
                if !try_acquire_client_slot(&rt.active_clients) {
                    let _ = client.set_write_timeout(Some(Duration::from_secs(2)));
                    reply(&mut client, "HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\nRetry-After: 2\r\n\r\n");
                    continue;
                }
                let rt2 = rt.clone();
                let spawn = std::thread::Builder::new().name("shabgard-vpeen-client".into()).spawn(move || {
                    let _guard = ClientGuard(rt2.clone());
                    let _ = handle_client(client, &rt2);
                });
                if spawn.is_err() {
                    rt.active_clients.fetch_sub(1, Ordering::AcqRel);
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => break,
        }
    }
}

fn read_head(s: &mut TcpStream, limit: usize) -> io::Result<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(512);
    let mut b = [0u8; 1];
    loop {
        match s.read(&mut b) {
            Ok(0) => {
                if out.is_empty() {
                    return Ok(out);
                }
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "incomplete HTTP headers"));
            }
            Ok(_) => {
                out.push(b[0]);
                if out.ends_with(b"\r\n\r\n") {
                    break;
                }
                if out.len() >= limit {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "header too large"));
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

fn reply(client: &mut TcpStream, msg: &str) {
    let _ = client.write_all(msg.as_bytes());
    let _ = client.flush();
}

struct BodyBudgetGuard<'a> {
    counter: &'a AtomicUsize,
    reserved: usize,
}

impl<'a> BodyBudgetGuard<'a> {
    fn new(counter: &'a AtomicUsize) -> Self {
        Self { counter, reserved: 0 }
    }

    fn reserve(&mut self, bytes: usize) -> io::Result<()> {
        let mut current = self.counter.load(Ordering::Acquire);
        loop {
            let Some(next) = current.checked_add(bytes) else {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "proxy body budget exhausted"));
            };
            if next > MAX_TOTAL_PROXY_BODY_BYTES {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "proxy body budget exhausted"));
            }
            match self.counter.compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => {
                    self.reserved += bytes;
                    return Ok(());
                }
                Err(actual) => current = actual,
            }
        }
    }
}

impl Drop for BodyBudgetGuard<'_> {
    fn drop(&mut self) {
        if self.reserved > 0 {
            self.counter.fetch_sub(self.reserved, Ordering::AcqRel);
        }
    }
}

fn handle_client(mut client: TcpStream, rt: &Arc<Rt>) -> io::Result<()> {
    // سوکتِ پذیرفته‌شده از listenerِ غیربلاکینگ ممکن است غیربلاکینگ باشد
    let _ = client.set_nonblocking(false);
    let _ = client.set_nodelay(true);
    let _ = client.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = client.set_write_timeout(Some(Duration::from_secs(20)));
    let head = match read_head(&mut client, 65536) {
        Ok(head) => head,
        Err(e) if e.kind() == io::ErrorKind::InvalidData => {
            reply(&mut client, "HTTP/1.1 431 Request Header Fields Too Large\r\nConnection: close\r\n\r\n");
            return Ok(());
        }
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
            reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
            return Ok(());
        }
        Err(e) => return Err(e),
    };
    if head.is_empty() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&head);
    let mut lines = text.split("\r\n");
    let first = lines.next().unwrap_or("");
    let parts: Vec<&str> = first.split_whitespace().collect();
    if parts.len() != 3 || (parts[2] != "HTTP/1.0" && parts[2] != "HTTP/1.1") {
        reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
        return Ok(());
    }
    let method = parts[0];
    let target = parts[1];
    let version = parts[2];

    if method.eq_ignore_ascii_case("CONNECT") {
        let Some((host, port)) = split_host_port(target) else {
            reply(&mut client, "HTTP/1.1 400 Bad Request\r\n\r\n");
            return Ok(());
        };
        let _ = client.set_read_timeout(None);
        match open_tunnel(rt, &host, port) {
            Ok(tls) => {
                reply(&mut client, "HTTP/1.1 200 Connection established\r\n\r\n");
                tunnel(client, tls, rt);
            }
            Err(e) => {
                log(format!("VPeeN: تونل به {host}:{port} باز نشد: {}", e.msg));
                let _ = client.set_write_timeout(Some(Duration::from_secs(5)));
                reply(&mut client, "HTTP/1.1 502 Bad Gateway\r\nProxy-Status: vpeen-upstream-failed\r\n\r\n");
            }
        }
        return Ok(());
    }

    // ── HTTP ساده (absolute-form) ──
    let Ok(url) = url::Url::parse(target) else {
        reply(&mut client, "HTTP/1.1 400 Bad Request\r\n\r\n");
        return Ok(());
    };
    if url.scheme() != "http" && url.scheme() != "https" {
        reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
        return Ok(());
    }
    let host = url.host_str().unwrap_or("").to_string();
    let port = url.port_or_known_default().unwrap_or(80);
    if host.is_empty() {
        reply(&mut client, "HTTP/1.1 400 Bad Request\r\n\r\n");
        return Ok(());
    }
    let path = match url.query() {
        Some(q) => format!("{}?{}", url.path(), q),
        None => url.path().to_string(),
    };

    // هدرها را جمع کن؛ hop-by-hop حذف می‌شود
    let mut out: Vec<String> = vec![format!("{method} {path} {version}")];
    let mut content_length: Option<usize> = None;
    let mut saw_content_length = false;
    let mut chunked = false;
    let mut saw_transfer_encoding = false;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
            return Ok(());
        };
        let lname = name.trim().to_ascii_lowercase();
        if lname.is_empty() || !lname.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
            return Ok(());
        }
        if matches!(
            lname.as_str(),
            "proxy-connection" | "proxy-authorization" | "proxy-authenticate"
                | "keep-alive" | "connection" | "te" | "trailers" | "upgrade"
        ) {
            continue;
        }
        if lname == "content-length" {
            if saw_content_length {
                reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
                return Ok(());
            }
            saw_content_length = true;
            let Ok(n) = value.trim().parse::<usize>() else {
                reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
                return Ok(());
            };
            if n > MAX_PROXY_BODY_BYTES {
                reply(&mut client, "HTTP/1.1 413 Content Too Large\r\nConnection: close\r\n\r\n");
                return Ok(());
            }
            content_length = Some(n);
            continue;
        }
        if lname == "transfer-encoding" {
            if saw_transfer_encoding || !value.trim().eq_ignore_ascii_case("chunked") {
                reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
                return Ok(());
            }
            saw_transfer_encoding = true;
            chunked = true;
            continue;
        }
        out.push(line.to_string());
    }
    if chunked && saw_content_length {
        reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
        return Ok(());
    }
    let mut body_budget = BodyBudgetGuard::new(&rt.body_bytes_in_use);
    let body = if chunked {
        match read_chunked(&mut client, &mut body_budget) {
            Ok(body) => body,
            Err(e) if e.kind() == io::ErrorKind::FileTooLarge => {
                reply(&mut client, "HTTP/1.1 413 Content Too Large\r\nConnection: close\r\n\r\n");
                return Ok(());
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                reply(&mut client, "HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\nRetry-After: 2\r\n\r\n");
                return Ok(());
            }
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                reply(&mut client, "HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
                return Ok(());
            }
            Err(e) => return Err(e),
        }
    } else if let Some(n) = content_length {
        if n > 0 {
            if body_budget.reserve(n).is_err() {
                reply(&mut client, "HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\nRetry-After: 2\r\n\r\n");
                return Ok(());
            }
            let mut buf = vec![0u8; n];
            client.read_exact(&mut buf)?;
            buf
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    out.push("Connection: close".to_string());
    out.push(format!("Content-Length: {}", body.len()));
    let req_bytes = format!("{}\r\n\r\n", out.join("\r\n")).into_bytes();

    let _ = client.set_read_timeout(None);
    let mut tls = match open_tunnel(rt, &host, port) {
        Ok(t) => t,
        Err(e) => {
            log(format!("VPeeN: اتصال به {host}:{port} برقرار نشد: {}", e.msg));
            let _ = client.set_write_timeout(Some(Duration::from_secs(5)));
            reply(&mut client, "HTTP/1.1 502 Bad Gateway\r\n\r\n");
            return Ok(());
        }
    };
    if tls.write_all(&req_bytes).is_err() || tls.write_all(&body).is_err() || tls.flush().is_err() {
        reply(&mut client, "HTTP/1.1 502 Bad Gateway\r\n\r\n");
        return Ok(());
    }
    drop(body);
    drop(body_budget);
    let _ = tls.sock.set_read_timeout(Some(Duration::from_secs(1)));
    let mut buf = [0u8; 32768];
    let mut last_activity = Instant::now();
    loop {
        if rt.stop.load(Ordering::Acquire) {
            break;
        }
        match tls.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                last_activity = Instant::now();
                if client.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                if last_activity.elapsed() > Duration::from_secs(120) {
                    break;
                }
                continue;
            }
            Err(_) => break,
        }
    }
    Ok(())
}

fn read_chunked(client: &mut TcpStream, budget: &mut BodyBudgetGuard<'_>) -> io::Result<Vec<u8>> {
    let mut body = Vec::new();
    loop {
        let line = read_http_line(client)?;
        let size = usize::from_str_radix(line.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad chunk size"))?;
        if size == 0 {
            // Bound trailers too; otherwise a peer can keep this handler occupied.
            let mut trailer_bytes = 0usize;
            let mut trailer_lines = 0usize;
            loop {
                let t = read_http_line(client)?;
                if t.is_empty() {
                    return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "incomplete chunk trailers"));
                }
                trailer_bytes = trailer_bytes.saturating_add(t.len());
                trailer_lines += 1;
                if trailer_bytes > 16 * 1024 || trailer_lines > 64 {
                    return Err(io::Error::new(io::ErrorKind::FileTooLarge, "chunk trailers too large"));
                }
                if t == "\r\n" {
                    break;
                }
            }
            return Ok(body);
        }
        if body.len().saturating_add(size) > MAX_PROXY_BODY_BYTES {
            return Err(io::Error::new(io::ErrorKind::FileTooLarge, "body too large"));
        }
        budget.reserve(size)?;
        let start = body.len();
        body.resize(start + size, 0);
        client.read_exact(&mut body[start..])?;
        let mut crlf = [0u8; 2];
        client.read_exact(&mut crlf)?;
        if crlf != *b"\r\n" {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid chunk terminator"));
        }
    }
}

fn split_host_port(t: &str) -> Option<(String, u16)> {
    let (host, port) = if let Some(rest) = t.strip_prefix('[') {
        let (host, port) = rest.split_once("]:")?;
        (host, port)
    } else {
        let (host, port) = t.rsplit_once(':')?;
        (host, port)
    };
    if host.is_empty() || host.bytes().any(|b| b.is_ascii_whitespace() || b == b'\r' || b == b'\n') {
        return None;
    }
    let port = port.parse::<u16>().ok()?;
    if port == 0 {
        return None;
    }
    Some((host.to_string(), port))
}

/// تونلِ دوطرفه بین کلاینت و TLSِ سرورِ VeePN — تک‌نخی و non-blocking.
/// (نسخهٔ قبلی با دو نخ و قفل روی rustls بود و گاهی دادهٔ Finished به سرور
/// نمی‌رسید؛ این‌جا همه‌چیز در یک حلقه و با WouldBlock پیش می‌رود.)
fn tunnel(client: TcpStream, tls: Tls, rt: &Rt) {
    let _ = client.set_nodelay(true);
    let _ = client.set_nonblocking(true);
    let _ = tls.sock.set_nonblocking(true);
    let mut tls = tls;
    let mut c2u: Vec<u8> = Vec::new();   // دادهٔ کلاینت که باید به TLS برود
    let mut u2c: Vec<u8> = Vec::new();   // دادهٔ سرور که باید به کلاینت برود
    let mut client_eof = false;
    let mut tls_eof = false;
    let mut tmp = [0u8; 32768];
    let mut last_activity = Instant::now();

    loop {
        if rt.stop.load(Ordering::Acquire) {
            break;
        }
        let mut progress = false;

        // ۱) کلاینت → بافر
        if !client_eof && c2u.len() < 256 * 1024 {
            match (&client).read(&mut tmp) {
                Ok(0) => { client_eof = true; progress = true; }
                Ok(n) => { c2u.extend_from_slice(&tmp[..n]); progress = true; }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => {}
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }

        // ۲) بافر → TLS
        if !c2u.is_empty() {
            match tls.write(&c2u) {
                Ok(0) => {}
                Ok(n) => { c2u.drain(..n); progress = true; }
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => {}
                Err(_) => break,
            }
        }
        match tls.flush() {
            Ok(()) => {}
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => {}
            Err(_) => break,
        }

        // ۳) TLS → بافر (تا جایی که داده هست)
        while u2c.len() < 256 * 1024 {
            match tls.read(&mut tmp) {
                Ok(0) => { tls_eof = true; progress = true; break; }
                Ok(n) => { u2c.extend_from_slice(&tmp[..n]); progress = true; }
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => break,
                Err(_) => { tls_eof = true; break; }
            }
        }

        // ۴) بافر → کلاینت
        if !u2c.is_empty() {
            loop {
                match (&client).write(&u2c) {
                    Ok(0) => break,
                    Ok(n) => { u2c.drain(..n); progress = true; }
                    Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => break,
                    Err(_) => { tls_eof = true; break; }
                }
                if u2c.is_empty() { break; }
            }
        }

        // پایان: سرور بست و داده‌ای نمانده؛ یا کلاینت بست و همه‌چیز فرستاده شد
        if tls_eof && u2c.is_empty() { break; }
        if client_eof && c2u.is_empty() && !tls.conn.wants_write() { break; }

        if progress {
            last_activity = Instant::now();
        } else {
            if last_activity.elapsed() > Duration::from_secs(15 * 60) {
                break; // ۱۵ دقیقه بی‌حرکتی واقعی → بستن تونلِ رهاشده
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    let _ = tls.conn.send_close_notify();
    let _ = tls.flush();
    let _ = client.shutdown(Shutdown::Both);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn upstream_status_parser_requires_exact_http_status_code() {
        assert_eq!(parse_http_status_line("HTTP/1.1 200 Connection established\r\n"), Some(200));
        assert_eq!(parse_http_status_line("HTTP/1.0 407 Proxy Authentication Required\r\n"), Some(407));
        assert_eq!(parse_http_status_line("HTTP/1.1 2000 Not a success\r\n"), None);
        assert_eq!(parse_http_status_line("HTTP/2 200 OK\r\n"), None);
        assert_eq!(parse_http_status_line("bad response 200\r\n"), None);
    }

    #[test]
    fn http_line_reader_rejects_truncation_and_oversize() {
        let mut partial = Cursor::new(b"HTTP/1.1 200".to_vec());
        assert_eq!(read_http_line(&mut partial).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);

        let mut too_long = Cursor::new(vec![b'a'; 8192]);
        assert_eq!(read_http_line(&mut too_long).unwrap_err().kind(), io::ErrorKind::InvalidData);

        let mut valid = Cursor::new(b"\r\nnext".to_vec());
        assert_eq!(read_http_line(&mut valid).unwrap(), "\r\n");
    }

    #[test]
    fn proxy_body_budget_is_aggregated_and_released() {
        let counter = AtomicUsize::new(0);
        {
            let mut first = BodyBudgetGuard::new(&counter);
            first.reserve(MAX_TOTAL_PROXY_BODY_BYTES - 1).unwrap();
            let mut second = BodyBudgetGuard::new(&counter);
            assert_eq!(second.reserve(2).unwrap_err().kind(), io::ErrorKind::WouldBlock);
        }
        assert_eq!(counter.load(Ordering::Acquire), 0);
    }

    #[test]
    fn embedded_vpeen_api_hosts_are_valid_https_hosts() {
        assert!(!DEFAULT_DOMAINS.is_empty());
        for host in DEFAULT_DOMAINS {
            assert!(valid_domain(host), "invalid pinned API host: {host}");
        }
    }

    #[test]
    fn api_host_validation_requires_clean_https_hostnames() {
        assert!(valid_domain("https://fallback.example.com"));
        assert!(valid_domain("https://sub-domain.example.net/"));
        assert!(!valid_domain("http://fallback.example.com"));
        assert!(!valid_domain("https://user@fallback.example.com"));
        assert!(!valid_domain("https://fallback.example.com:8443"));
        assert!(!valid_domain("https://127.0.0.1"));
        assert!(!valid_domain("https://bad..example.com"));
        assert!(!valid_domain("https://-bad.example.com"));
        assert!(!valid_domain("https://fallback.example.com/path"));
    }

    #[test]
    fn server_parser_rejects_wrapped_ports_bad_hosts_and_missing_credentials() {
        let value = json!([
            {"addresses":["edge.example.com"],"port":443,"username":"u","password":"p"},
            {"addresses":["8.8.8.8"],"port":443,"username":"u","password":"p"},
            {"addresses":["edge.example.com"],"port":65537,"username":"u","password":"p"},
            {"addresses":["127.0.0.1"],"port":443,"username":"u","password":"p"},
            {"addresses":["edge.example.com"],"port":443,"username":"","password":"p"},
            {"addresses":["edge.example.com"],"port":443,"username":"u","password":"p"}
        ]);
        let parsed = parse_servers(Some(&value));
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].port, 443);
        assert_eq!(parsed[1].addresses, vec!["8.8.8.8"]);
        assert_eq!(parsed[2].port, 443);
    }

    #[test]
    fn vpeen_server_address_filter_allows_public_and_rejects_local_or_reserved_ips() {
        for host in ["1.1.1.1", "8.8.8.8", "2606:4700:4700::1111", "2001:4860:4860::8888"] {
            assert!(valid_server_address(host), "public address rejected: {host}");
        }
        for host in [
            "0.0.0.0", "10.0.0.1", "100.64.0.1", "127.0.0.1", "169.254.1.1",
            "172.16.0.1", "192.0.0.1", "192.0.2.1", "192.168.1.1", "198.18.0.1",
            "198.51.100.1", "203.0.113.1", "224.0.0.1", "255.255.255.255",
            "::", "::1", "fc00::1", "fd00::1", "fe80::1", "ff02::1",
            "2001:db8::1", "2001:20::1", "2002::1", "localhost", "bad host"
        ] {
            assert!(!valid_server_address(host), "unsafe address accepted: {host}");
        }
    }

    #[test]
    fn connect_authority_rejects_empty_host_and_zero_port() {
        assert_eq!(split_host_port("example.com:443"), Some(("example.com".into(), 443)));
        assert_eq!(split_host_port("[2001:db8::1]:443"), Some(("2001:db8::1".into(), 443)));
        assert!(split_host_port(":443").is_none());
        assert!(split_host_port("example.com:0").is_none());
        assert!(split_host_port("example.com:abc").is_none());
    }

    #[test]
    #[ignore]
    fn vpeen_locations_and_ping() {
        let locs = locations(true).expect("locations failed");
        for l in &locs {
            println!("LOC {} {} {} {}", l.region, l.cc, l.city, l.country);
        }
        assert!(!locs.is_empty());
        let regs: Vec<String> = locs.iter().map(|l| l.region.clone()).collect();
        let pings = ping_regions(regs);
        for (r, ms) in &pings {
            println!("PING {r} = {ms}");
        }
        assert!(!pings.is_empty());
    }

    #[test]
    #[ignore]
    fn vpeen_real_connect() {
        let port = start_region(Some("gb-lnd")).expect("vpeen start failed");
        let px = ureq::Proxy::new(&format!("http://127.0.0.1:{port}")).unwrap();
        let agent = ureq::AgentBuilder::new().proxy(px).timeout(Duration::from_secs(25)).build();
        let r = agent.get("https://www.gstatic.com/generate_204").call().expect("https probe failed");
        assert_eq!(r.status(), 204);
        let r2 = agent.get("http://example.com/").call().expect("http probe failed");
        assert_eq!(r2.status(), 200);
        let r3 = agent.get("https://api.ipify.org/?format=json").call().expect("ip probe failed");
        let txt = r3.into_string().unwrap_or_default();
        println!("EXIT_IP_RESPONSE={txt}");
        stop();
    }
}
