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
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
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
const BUCKETS: &[&str] = &[
    "https://s3-oregon-1.s3-us-west-2.amazonaws.com/api.json",
    "https://proigor.com/payload.json",
];

const SERVERS_TTL_MS: u64 = 12 * 3600 * 1000;
const TOKEN_TTL_MS: u64 = 7 * 24 * 3600 * 1000;
const API_TIMEOUT: Duration = Duration::from_secs(12);
const DIAL_TIMEOUT: Duration = Duration::from_secs(9);
const MAX_ATTEMPTS: usize = 4;
const FAIL_COOLDOWN: Duration = Duration::from_secs(40);
const REFRESH_MIN_GAP: Duration = Duration::from_secs(15);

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
}

impl Api {
    fn load() -> Api {
        let path = app_data_dir().join("vpeen-state.json");
        let mut data = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .unwrap_or_else(|| json!({}));
        if !data.is_object() {
            data = json!({});
        }
        Api { path, state: Mutex::new(data) }
    }

    fn get(&self, key: &str) -> Value {
        self.state.lock().unwrap().get(key).cloned().unwrap_or(Value::Null)
    }

    fn set(&self, key: &str, val: Value) {
        let mut g = self.state.lock().unwrap();
        if !g.is_object() {
            *g = json!({});
        }
        g[key] = val;
        let tmp = self.path.with_extension("json.tmp");
        if let Ok(bytes) = serde_json::to_vec_pretty(&*g) {
            if std::fs::write(&tmp, bytes).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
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

    // ── domain rotation ────────────────────────────────────────────────────
    fn domains(&self) -> Vec<String> {
        let mut out: Vec<String> = DEFAULT_DOMAINS.iter().map(|s| s.to_string()).collect();
        let cached = self.get("reserve_domains");
        let fresh = cached.get("fetched_at").and_then(|v| v.as_u64()).unwrap_or(0);
        let extra: Vec<String> = if now_ms().saturating_sub(fresh) < 24 * 3600 * 1000
            && cached.get("free").and_then(|v| v.as_array()).map(|a| !a.is_empty()).unwrap_or(false)
        {
            cached["free"].as_array().unwrap().iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()
        } else {
            let found = self.fetch_reserve_domains();
            if !found.is_empty() {
                self.set("reserve_domains", json!({ "free": found, "fetched_at": now_ms() }));
                found
            } else {
                cached.get("free").and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default()
            }
        };
        for d in extra {
            let d = d.trim().trim_end_matches('/').to_string();
            if valid_domain(&d) && !out.contains(&d) {
                out.push(d);
            }
        }
        out
    }

    fn fetch_reserve_domains(&self) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for bucket in BUCKETS {
            let Ok(resp) = ureq::get(bucket).set("User-Agent", UA).timeout(Duration::from_secs(6)).call() else { continue };
            let Ok(v) = resp.into_json::<Value>() else { continue };
            let mut push = |u: &str| {
                let u = u.trim().trim_end_matches('/').to_string();
                if valid_domain(&u) && !found.contains(&u) && found.len() < 10 {
                    found.push(u);
                }
            };
            if let Some(arr) = v.get("domains").and_then(|d| d.get("free")).and_then(|f| f.as_array()) {
                for u in arr.iter().filter_map(|x| x.as_str()) { push(u); }
            }
            match v.get("free") {
                Some(Value::String(s)) => push(s),
                Some(Value::Array(a)) => for u in a.iter().filter_map(|x| x.as_str()) { push(u); },
                _ => {}
            }
        }
        found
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
        let attempts = domains.len().min(10).max(1);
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

/// فهرستِ منطقه‌های رایگان / سرورهای قابل انتخاب (کش‌شده).
pub fn locations(force: bool) -> Result<Vec<Loc>, String> {
    Api::load().locations(force)
}

fn valid_domain(u: &str) -> bool {
    if !u.starts_with("https://") || u.len() > 160 || u.len() < 12 {
        return false;
    }
    let rest = &u[8..];
    if rest.is_empty() || rest.contains(' ') || rest.contains('/') || rest.contains('@') {
        return false;
    }
    let host = rest.split(':').next().unwrap_or("");
    host.contains('.') && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
}

fn msg_of(v: &Value) -> String {
    if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
        return m.to_string();
    }
    let s = v.to_string();
    s.chars().take(160).collect()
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
            let v = r.into_json::<Value>().unwrap_or(Value::Null);
            Ok((st, v))
        }
        Err(ureq::Error::Status(code, r)) => {
            let v = r.into_json::<Value>().unwrap_or(Value::Null);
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
    for it in arr {
        let addresses: Vec<String> = it
            .get("addresses")
            .and_then(|a| a.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string()).collect())
            .unwrap_or_default();
        let port = it.get("port").and_then(|p| p.as_u64()).unwrap_or(0) as u16;
        if addresses.is_empty() || port == 0 {
            continue;
        }
        out.push(Srv {
            addresses,
            port,
            username: it.get("username").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            password: it.get("password").and_then(|x| x.as_str()).unwrap_or("").to_string(),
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
        .collect();
    if addrs.is_empty() {
        return Err(format!("no address for {host}"));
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
    let mut out: Vec<u8> = Vec::with_capacity(64);
    let mut b = [0u8; 1];
    loop {
        let n = s.read(&mut b)?;
        if n == 0 {
            break;
        }
        out.push(b[0]);
        if out.ends_with(b"\r\n") || out.len() > 8192 {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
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
    let name = match rustls::pki_types::ServerName::try_from(sni.clone()) {
        Ok(n) => n,
        Err(e) => return Err(DialErr::new(format!("bad server name {sni}: {e}"))),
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
    // هدرهای پاسخ را مصرف کن
    loop {
        match read_http_line(&mut tls) {
            Ok(l) if !l.is_empty() && l != "\r\n" => continue,
            _ => break,
        }
    }
    if status_line.contains(" 200") {
        let _ = tls.sock.set_read_timeout(None);
        let _ = tls.sock.set_write_timeout(None);
        return Ok(tls);
    }
    let code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok());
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
    let name = rustls::pki_types::ServerName::try_from(host.to_string()).ok()?;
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
    });
    *cur().lock().unwrap() = Some(rt.clone());

    std::thread::spawn(move || accept_loop(listener, rt));
    Ok(port)
}

fn accept_loop(listener: TcpListener, rt: Arc<Rt>) {
    loop {
        if rt.stop.load(Ordering::SeqCst) {
            break;
        }
        match listener.accept() {
            Ok((client, _)) => {
                let rt2 = rt.clone();
                std::thread::spawn(move || {
                    let _ = handle_client(client, &rt2);
                });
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
            Ok(0) => break,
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

fn handle_client(mut client: TcpStream, rt: &Arc<Rt>) -> io::Result<()> {
    // سوکتِ پذیرفته‌شده از listenerِ غیربلاکینگ ممکن است غیربلاکینگ باشد
    let _ = client.set_nonblocking(false);
    let _ = client.set_nodelay(true);
    let _ = client.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = client.set_write_timeout(Some(Duration::from_secs(20)));
    let head = read_head(&mut client, 65536)?;
    if head.is_empty() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&head);
    let mut lines = text.split("\r\n");
    let first = lines.next().unwrap_or("");
    let parts: Vec<&str> = first.split_whitespace().collect();
    if parts.len() < 3 {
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
                tunnel(client, tls);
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
    let host = url.host_str().unwrap_or("").to_string();
    let port = url.port().unwrap_or(80);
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
    let mut chunked = false;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else { continue };
        let lname = name.trim().to_ascii_lowercase();
        if matches!(
            lname.as_str(),
            "proxy-connection" | "proxy-authorization" | "proxy-authenticate"
                | "keep-alive" | "connection" | "te" | "trailers" | "upgrade"
        ) {
            continue;
        }
        if lname == "content-length" {
            content_length = value.trim().parse::<usize>().ok();
            continue;
        }
        if lname == "transfer-encoding" && value.to_ascii_lowercase().contains("chunked") {
            chunked = true;
            continue;
        }
        out.push(line.to_string());
    }
    let body = if chunked {
        read_chunked(&mut client)?
    } else if let Some(n) = content_length {
        if n > 0 {
            let mut buf = vec![0u8; n.min(64 * 1024 * 1024)];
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
    let _ = tls.sock.set_read_timeout(Some(Duration::from_secs(60)));
    let mut buf = [0u8; 32768];
    loop {
        match tls.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if client.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    Ok(())
}

fn read_chunked(client: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut body = Vec::new();
    loop {
        let line = read_http_line(client)?;
        let size = usize::from_str_radix(line.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad chunk size"))?;
        if size == 0 {
            // trailerها تا خطِ خالی
            loop {
                let t = read_http_line(client)?;
                if t.is_empty() || t == "\r\n" || t == "\n" {
                    break;
                }
            }
            return Ok(body);
        }
        if body.len() + size > 32 * 1024 * 1024 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "body too large"));
        }
        let start = body.len();
        body.resize(start + size, 0);
        client.read_exact(&mut body[start..])?;
        let mut crlf = [0u8; 2];
        client.read_exact(&mut crlf)?;
    }
}

fn split_host_port(t: &str) -> Option<(String, u16)> {
    if let Some(rest) = t.strip_prefix('[') {
        let (h, p) = rest.split_once("]:")?;
        return Some((h.to_string(), p.parse().ok()?));
    }
    let (h, p) = t.rsplit_once(':')?;
    Some((h.to_string(), p.parse().ok()?))
}

/// تونلِ دوطرفه بین کلاینت و TLSِ سرورِ VeePN — تک‌نخی و non-blocking.
/// (نسخهٔ قبلی با دو نخ و قفل روی rustls بود و گاهی دادهٔ Finished به سرور
/// نمی‌رسید؛ این‌جا همه‌چیز در یک حلقه و با WouldBlock پیش می‌رود.)
fn tunnel(client: TcpStream, tls: Tls) {
    let _ = client.set_nodelay(true);
    let _ = client.set_nonblocking(true);
    let _ = tls.sock.set_nonblocking(true);
    let mut tls = tls;
    let mut c2u: Vec<u8> = Vec::new();   // دادهٔ کلاینت که باید به TLS برود
    let mut u2c: Vec<u8> = Vec::new();   // دادهٔ سرور که باید به کلاینت برود
    let mut client_eof = false;
    let mut tls_eof = false;
    let mut tmp = [0u8; 32768];
    let mut idle = 0u32;

    loop {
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
            idle = 0;
        } else {
            idle += 1;
            if idle > 20000 { break; }   // ~۲۰۰ ثانیه بی‌حرکتی → ببند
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
