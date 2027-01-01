// حافظهٔ تواناییِ کانفیگ ─ کدام کانفیگ با Fragment (finalmask) وصل نمی‌شود.
// قبلاً این دانش فقط دستِ کاربر بود و بعضی کانفیگ‌ها با روشن‌کردنِ دکمهٔ DPI قطع می‌شدند.
// حالا نتیجهٔ هر اتصال همین‌جا ثبت می‌شود و دفعهٔ بعد خودکار بدونِ Fragment وصل می‌شویم.
use super::*;

const CAPS_FILE: &str = "caps.json";
const CAPS_TTL_MS: i64 = 7 * 24 * 3600 * 1000;   // ۷ روز اعتبار (نت/سرور عوض می‌شود)

#[derive(Serialize, Deserialize, Default)]
struct CapsFile {
    /// (لینک، زمانِ ثبت) — کانفیگ‌هایی که با Fragment دست‌دهی نشدند
    #[serde(default)]
    frag_bad: Vec<(String, i64)>,
}

fn caps_path() -> PathBuf { app_data_dir().join(CAPS_FILE) }

fn load() -> CapsFile {
    std::fs::read_to_string(caps_path()).ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save(c: &CapsFile) {
    let _ = std::fs::write(caps_path(), serde_json::to_vec(c).unwrap_or_default());
}

/// آیا این کانفیگ تازگی با Fragment شکست خورده است؟
pub fn frag_known_bad(link: &str) -> bool {
    let now = now_ms();
    load().frag_bad.iter().any(|(l, t)| l == link && now - t < CAPS_TTL_MS)
}

/// نتیجهٔ یک اتصال را ثبت کن. `frag_used` = Fragment واقعاً اعمال شد یا نه.
/// شکستِ کامل چیزی دربارهٔ Fragment نمی‌گوید، پس ثبت نمی‌شود.
pub fn note(link: &str, frag_used: bool, ok: bool) {
    if !ok { return }
    let now = now_ms();
    let mut c = load();
    c.frag_bad.retain(|(l, t)| l != link && now - t < CAPS_TTL_MS);
    if !frag_used {
        c.frag_bad.push((link.to_string(), now));
        if c.frag_bad.len() > 2000 {          // سقفِ فایل
            let extra = c.frag_bad.len() - 2000;
            c.frag_bad.drain(0..extra);
        }
    }
    save(&c);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_roundtrip() {
        let c = CapsFile { frag_bad: vec![("vless://a".to_string(), 1)] };
        let j = serde_json::to_string(&c).unwrap();
        let back: CapsFile = serde_json::from_str(&j).unwrap();
        assert_eq!(back.frag_bad.len(), 1);
        assert_eq!(back.frag_bad[0].0, "vless://a");
    }
}
