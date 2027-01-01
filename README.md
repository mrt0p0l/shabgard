<div dir="rtl">

# 🌙 شبگرد — Shabgard

کلاینتِ ضدِ سانسورِ ویندوزی — سریع، سبک، بدونِ حسابِ کاربری.

شبگرد یک اپِ ویندوزی با سورسِ قابل‌بررسی (source-available) برای دورزدنِ فیلترینگ است: کانفیگ‌های آماده از منابعِ عمومی می‌گیرد، تست می‌کند، و با یک کلیک وصل می‌شود. بدون حسابِ کاربری و آنالیتیکس؛ برای فهرست کانفیگ، تست اتصال/سرعت و اطلاعات IP به سرویس‌های بیرونی درخواست می‌فرستد (جزئیات در بخش حریم خصوصی).

![شبگرد — بنر تبلیغاتی تم لینیر](assets/banner-linear.png)

<details>
<summary>🖼️ سایر تم‌ها</summary>

| | |
|---|---|
| ![بنتو](assets/banner-bento.png) | ![OLED سوئیسی](assets/banner-oled.png) |
| ![کِلِی نرم](assets/banner-clay.png) | ![متریال](assets/banner-material.png) |
| ![تکتایل رامس](assets/banner-tactile.png) | |

</details>

## ✨ امکانات

- **پروتکل‌ها:** VLESS / VMess / Trojan / Shadowsocks / Hysteria2 / TUIC / WireGuard / AnyTLS / XHTTP + REALITY، ECH، Fragment
- **حالت‌های اتصال:** پراکسیِ سیستم · TUN (همه‌ی برنامه‌ها) · گیم (کم‌تأخیر + بوستِ سیستم)
- **Cloudflare WARP داخلی:** ثبت‌نام خودکار + اسکنر endpoint + gool (WARP دولایه) — همه مجانی
- **پرفراپ:** کنترل هر برنامه — از تونل برود، مستقیم، یا بلاک (برنامه‌های Store هم پشتیبانی می‌شوند)
- **موتور تست سریع:** همه‌ی سرورها در یک پروسه مشترک — ده‌ها برابر سریع‌تر از روش سنتی
- **تأییدِ ترافیک واقعی:** قبل از تغییر پراکسی، ۶۴KiB داده از تونل عبور می‌کند؛ صرفِ بازشدن پورت به معنی اتصال سالم نیست
- **TLS امن:** پرچم‌های `allowInsecure` و `insecure=1` از کانفیگ‌های واردشده نمی‌توانند بررسی گواهی را خاموش کنند
- **کش هوشمند:** کانفیگ‌های مرده فراموش می‌شوند، زنده‌ها اول لیست می‌آیند
- **مصرفِ سقف‌دار:** تستِ پس‌زمینه بدونِ هیچ دانلود؛ هر «تستِ همه» حداکثر ۳۲MB (بقیه فقط پینگ) — مناسبِ سیم‌کارت
- **ضدِ DPI خودآموز:** هر کانفیگ یادش می‌ماند با Fragment وصل می‌شود یا نه؛ کانفیگِ ناسازگار خودکار بدونِ Fragment وصل می‌شود
- **VPeeN (رایگان):** تبِ جدا برای شبکهٔ رایگانِ VeePN — بدونِ اکانت و ثبت‌نام، سرور و کلید خودکار
- **بلک‌اوت:** رابط و اسکریپت‌های رلهٔ شخصی از مسیر Google + Cloudflare؛ اجرای رله به باینریِ جداگانهٔ `relay.exe` نیاز دارد که در این سورس/بسته توزیع نمی‌شود و تا زمانِ تأمینِ باینریِ معتبر غیرفعال است
- **حریم خصوصی:** بدون حساب و آنالیتیکس؛ پاک‌سازیِ لاگِ فعالیت و فایل‌های موقت از داخل برنامه
- **به‌روزرسانی:** فقط build امضاشده‌ای که ناشرِ دقیقش هنگام build pin شده باشد می‌تواند updater را فعال کند؛ در build توسعه‌ای/بدون ناشرِ pinشده، آپدیت خودکار عمداً غیرفعال است

## 📥 نصب

1. آخرین `Shabgard_x.x.x_x64-setup.exe` را از [Releases](../../releases) دانلود کن
2. نصب کن. در اولین اتصال، اگر هسته‌ای لازم باشد، برنامه ازت اجازه می‌گیرد آن را از منبع رسمی دانلود و SHA-256 آن را بررسی کند.
3. تمام — بعد از نصب هستهٔ لازم وصل شو

## 🛠 عیب‌یابی اینترنت

دکمهٔ «تعمیر اینترنت» اتصال شبگرد را می‌بندد، پراکسی را فقط در صورتِ تطابق با پراکسیِ ثبت‌شدهٔ خودِ شبگرد بازیابی می‌کند و DNS را تازه‌سازی می‌کند. اگر Game Boost ناقص مانده باشد، برای برگرداندن snapshot ذخیره‌شده دسترسی ادمین می‌گیرد. «ریست کامل شبکه» اختیاری است و Winsock/TCP-IP را بازنشانی می‌کند؛ ممکن است تنظیمات IP ثابت یا دستی تغییر کند و ری‌استارت لازم شود.

**محدودیت مهم TUN:** برای جلوگیری از باقی‌ماندن فیلترهای WFP و قطع اینترنت پس از بستن اجباری sing-box، `strict_route` فعلاً خاموش است. بنابراین حالت TUN هنوز kill-switch تضمین‌شده یا محافظت کامل در برابر نشت DNS/IPv6 ارائه نمی‌کند. تا وقتی نصب و پاک‌سازی WFP روی نسخه‌های مختلف Windows آزمایش نشده، نباید این قابلیت را «نشت‌ناپذیر» فرض کرد.

## 🔒 حریم خصوصی

شبگرد حساب کاربری یا آنالیتیکسِ اختصاصی ندارد، اما برای کارکردش به سرویس‌های بیرونی وصل می‌شود: دریافت فهرست کانفیگ از منابع عمومی و GitHub/CDN، تست سرعت از Cloudflare، و بررسی IP/ISP/کشور از سرویس‌هایی مانند `api.ip.sb`، `ipwho.is` و `ip-api.com`. این سرویس‌ها می‌توانند IP عمومی و فرادادهٔ درخواست را ببینند.

**توجه ویژه دربارهٔ VPeeN:** این قابلیت یک شناسهٔ نصبِ تصادفی و پایدار (`udid`) می‌سازد و آن را همراه نسخهٔ برنامه، نام دستگاه و منطقهٔ زمانی برای APIهای شخص ثالث VeePN می‌فرستد تا توکن و فهرست سرورها را بگیرد. فایل `%LOCALAPPDATA%\Shabgard\vpeen-state.json` شامل این شناسه، توکن Bearer و اطلاعات ورود سرورهای موقت است و در نسخهٔ فعلی به‌صورت متنِ ساده ذخیره می‌شود؛ هر برنامه‌ای که با همان حساب ویندوزی به فایل دسترسی داشته باشد می‌تواند آن‌ها را بخواند. دامنه‌های API مربوط به VPeeN اکنون فقط از فهرست ثابتِ داخل سورس انتخاب می‌شوند؛ دامنه‌های جایگزینِ unsigned از bucketهای بیرونی دریافت نمی‌شوند، چون می‌توانستند مقصد ارسال توکن Bearer را عوض کنند. پاسخ سرور فقط hostname یا IP عمومی را می‌پذیرد و IPهای local/private/reserved و مقصدهایی که DNS آن‌ها به چنین IPهایی resolve شود رد می‌شوند. خودِ این میزبان‌های ثابت همچنان مقصدهای شخص ثالث هستند و باید در مدل اعتماد VPeeN در نظر گرفته شوند. فایل state هنوز متنِ ساده است؛ علاوه بر آن، کلید خصوصی X25519 مربوط به WARP هم در `%LOCALAPPDATA%\Shabgard\warp.json` به‌صورت متنِ ساده ذخیره می‌شود. پاک‌سازی حریم خصوصی در صورت غیرفعال‌بودن WARP/Aether آن را حذف می‌کند، اما رمزگذاری DPAPI همچنان لازم است؛ برای محیط‌های حساس از VPeeN/WARP استفاده نکن.

لاگ فعالیتِ سایت‌ها به‌صورت محلی نگه‌داری می‌شود. دکمهٔ پاک‌سازی، لاگ و فایل‌های موقت را حذف می‌کند و وقتی VPeeN فعال نیست، شناسه و توکن و credentialهای ذخیره‌شدهٔ آن را نیز پاک می‌کند؛ snapshotهای لازم برای بازیابیِ شبکه عمداً حفظ می‌شوند. خودِ ترافیک VPN نیز از سرور انتخابی عبور می‌کند.

سورس برای بررسی در دسترس است؛ اما طبق مجوزِ همین پروژه، بازنشر و تغییر بدون اجازه مجاز نیست، بنابراین آن را «متن‌باز» به معنای مجوزهای OSI معرفی نمی‌کنیم.

## 🛠 ساخت از سورس

در ویندوز برای ساخت ساده‌تر، فایل `build.bat` را با دوبار کلیک اجرا کن. این فایل پیش‌نیازهای Node.js، Rust/MSVC و Visual Studio C++ Build Tools را بررسی می‌کند؛ اگر NSIS روی سیستم نصب نباشد، نسخهٔ portable رسمی NSIS 3.13 را بدون نیاز به دسترسی Administrator در پوشهٔ `.tools` دانلود و با SHA-256 ثابت اعتبارسنجی می‌کند. سپس وابستگی‌ها و تست‌های سورس/Rust را اجرا می‌کند و نصب‌کنندهٔ NSIS می‌سازد. در طول اجرا می‌توانی انتخاب کنی که هسته‌های Xray، sing-box و Wintun با نسخه و SHA-256 تأییدشده داخل نصب‌کننده قرار بگیرند یا هنگام اولین استفاده دانلود شوند.

ساخت دستی از ترمینال:

```bash
npm ci
npm run check
npm run tauri -- build
```

نیازمندی: Node.js 18+، Rust با MSVC، Visual Studio C++ Build Tools و WebView2. فایل‌های باینری شخص ثالث داخل ZIP سورس نیستند. در بستهٔ انتشار ویندوز، CI نسخه‌های pin‌شدهٔ Xray، sing-box و Wintun را با SHA-256 بررسی می‌کند و در `resources/binaries` قرار می‌دهد؛ برنامه آن‌ها را از همان‌جا اجرا می‌کند. دانلودِ زمان اجرا با همان اعتبارسنجی، fallback برای build توسعه‌دهنده/portable و نصب ناقص است. نسخه‌های pin‌شدهٔ فعلی: Xray 26.11.9 و sing-box 1.13.19. این‌ها جدیدترین نسخه‌های upstream نیستند؛ عمداً بدون آزمون ارتقا داده نشده‌اند. Xray 26.12.22 قالب تو‌در‌توی `settings.vnext` و `settings.servers` را برای چند outbound حذف کرده و builder فعلی شبگرد هنوز آن قالب را می‌سازد. پیش از ارتقا باید builder مهاجرت کند و تمام کانفیگ‌ها با `xray run -test` و سناریوهای TUN/Proxy آزموده شوند.

برای فعال‌کردن updater در build انتشار، متغیر محیطی `SHABGARD_UPDATE_CERT_SHA256` را پیش از build با fingerprint شصت‌وچهاررقمی SHA-256 از دادهٔ DER گواهی Authenticode ناشر تنظیم کن و فایل‌های انتشار را با همان گواهی امضا کن. این مقدار fingerprint خودِ گواهی است، نه Subject یا thumbprint قدیمی SHA-1. بدون این مقدار، updater به‌صورت fail-closed غیرفعال می‌ماند. `SHABGARD_PFX` یا `SHABGARD_CERT_THUMBPRINT` برای امضای خودِ فایل build لازم است.

**توجه:** باینری `relay.exe` در این سورس توزیع نشده است؛ کد Worker/GAS به‌تنهایی برای اجرای قابلیت رله کافی نیست. هستهٔ رله را فقط از منبع رسمی و همراه با hash/امضای قابل‌تأیید اضافه کن.

برای استقرار Relay، مقدار `RELAY_AUTH_KEY` را در Cloudflare Worker به‌صورت Secret تنظیم کن (یا از کدِ Worker تولیدشده توسط Wizard فقط در حساب خصوصی خودت استفاده کن) و همان کلید را در Google Apps Script نگه دار؛ کلید را در مخزن عمومی یا issue منتشر نکن. کلید رله فقط در `sessionStorage` همان نشست WebView نگه داشته می‌شود و به‌طور موقت در `%LOCALAPPDATA%\Shabgard\relay-config.json` هنگام اجرای پردازهٔ رله ذخیره می‌شود؛ نسخه‌های قدیمیِ ذخیره‌شده در `localStorage` نیز هنگام اجرا حذف می‌شوند؛ قطع عادی و recovery شروع برنامه فایل کانفیگ را حذف می‌کنند، اما بدافزارِ تحت همان حساب ویندوز می‌تواند تا زمان حضور فایل آن را بخواند. `WORKER_URL` هم باید hostname دقیق Worker باشد. `npm run check` فقط بررسی ایستای سورس را انجام می‌دهد و جایگزین تستِ واقعیِ PowerShell، TUN، Wintun، نصب‌کننده و شبکه نیست.

## ⚖️ مجوز

© شبگرد — تمام حقوق محفوظ است. مشاهده، دانلود، و استفادهٔ شخصی آزاد است؛ بازنشر، ویرایش، و استفادهٔ تجاری بدونِ اجازهٔ صاحبِ اثر مجاز نیست.

</div>

---

<div dir="ltr">

# 🌙 Shabgard

Windows anti-censorship client — fast, lightweight, no account needed.

Shabgard fetches public configs, tests them, and connects with one click. It has no account system or analytics.

## Features

- **Protocols:** VLESS / VMess / Trojan / Shadowsocks / Hysteria2 / TUIC / WireGuard / AnyTLS / XHTTP + REALITY, ECH, Fragment
- **Connection modes:** System proxy · TUN (all apps) · Game mode (low latency + system boost)
- **Built-in Cloudflare WARP:** auto-registration + endpoint scanner + gool (WARP-in-WARP)
- **Proxifier-style routing:** per-app tunnel/direct/block (Store apps supported)
- **Fast test engine:** all servers in one shared process — orders of magnitude faster
- **Real traffic verification:** 64 KiB must pass through the tunnel before the system proxy is changed; an open local port alone is not treated as a healthy connection
- **TLS safety:** imported `allowInsecure` / `insecure=1` flags cannot silently disable certificate verification
- **Smart cache:** dead configs are forgotten, alive ones float to the top
- **VPeeN (free):** a separate tab for the free VeePN network — no account, no sign-up, servers and keys fetched automatically
- **Blackout relay:** personal relay UI and Google + Cloudflare scripts; runtime also requires a separate `relay.exe` binary that is not shipped in this source/package and remains unavailable until a trusted binary is supplied
- **Privacy:** no account or analytics; in-app cleanup for local activity logs and temporary files
- **Updates:** the updater only runs when a signed publisher is pinned at build time; development/unsigned builds intentionally fail closed and have auto-update disabled

## Install

Grab the latest setup from [Releases](../../releases) and install it. On first connect, if a core is missing, Shabgard asks permission to download it from the official source and verifies its pinned SHA-256 before use.

## Internet troubleshooting

The Repair button disconnects Shabgard, restores the system proxy only when it still matches Shabgard's recorded settings, and refreshes DNS. If Game Boost left system changes behind, it requests elevation to restore the saved rollback snapshot. Full network reset is optional; it resets Winsock/TCP-IP, may affect static/manual IP settings, and requires a Windows restart.

**TUN limitation:** `strict_route` is currently disabled to avoid leaving Windows WFP filters behind when sing-box is forcibly terminated. Therefore TUN is not yet a guaranteed fail-closed kill switch and does not guarantee complete DNS/IPv6 leak protection. Do not describe it as leak-proof until WFP install/removal has been verified across supported Windows versions.

## Privacy

Shabgard has no user account or first-party analytics, but it contacts third-party services to fetch public config lists, run speed tests (Cloudflare), and look up public IP/ISP/country data (including `api.ip.sb`, `ipwho.is`, and `ip-api.com`). Those services can see your public IP and request metadata.

**VPeeN privacy/security notice:** VPeeN creates a persistent random installation identifier (`udid`) and sends it with the app version, device name, and time zone to third-party VeePN APIs to obtain an access token and server list. `%LOCALAPPDATA%\Shabgard\vpeen-state.json` stores that identifier, the Bearer token, and temporary server credentials in plaintext in this version. Other processes running as the same Windows user may be able to read them. VPeeN now uses only the API hostnames pinned in the source; unsigned fallback hostnames are no longer downloaded from external buckets because they could redirect the Bearer token to an attacker-controlled domain. Server entries accept hostnames or public IP addresses only; local, private, reserved IPs and DNS resolutions to those ranges are rejected. Those fixed hosts remain third-party destinations and must still be included in the VPeeN trust model. The state file is still plaintext; do not use VPeeN in a sensitive environment. Cloudflare WARP also stores its X25519 private key in `%LOCALAPPDATA%\Shabgard\warp.json` as plaintext; privacy wipe removes it when WARP/Aether is not active, but DPAPI protection is still needed.

Website activity is written to a local log. The wipe action removes that log and temporary connection files; when VPeeN is not active, it also removes the saved installation ID, Bearer token and temporary server credentials. Pending Game Boost rollback snapshots are retained until recovery. VPN traffic itself is routed through the selected server.

The source is available for inspection. However, this project’s own license does not permit redistribution or modification without permission, so it is source-available rather than OSI open source.

## Build

On Windows, double-click `build.bat` for a guided x64 build. It checks Node.js, Rust/MSVC and the Windows SDK. If NSIS is not already installed, it downloads the official portable NSIS 3.13 ZIP into `.tools` (no administrator rights required) and verifies its pinned SHA-256 before use. It then installs locked npm dependencies, runs source checks and Rust unit tests, and creates the NSIS installer. It offers an optional step to download and bundle the exact SHA-256-pinned Xray, sing-box and Wintun archives used by Windows CI; choose `N` to skip bundled cores and let Shabgard download missing cores when first needed. The helper downloads are verified before being copied into `src-tauri/binaries`.

```bash
npm ci
npm run check
npm run tauri build
```

Requires: Node.js 18+, Rust with MSVC, Visual Studio C++ Build Tools, and WebView2. Third-party binaries are not included in the source ZIP. The Windows CI downloads pinned Xray, sing-box and Wintun artifacts, verifies their SHA-256 hashes, and bundles them under `resources/binaries`; the app resolves them from that resource directory. Verified on-demand download remains a fallback for developer/portable builds and incomplete installs. Current pins: Xray 26.11.9 and sing-box 1.13.19. These are not the newest upstream releases; they are pinned conservatively. Xray 26.12.22 removed nested `settings.vnext` and `settings.servers` forms for several outbounds, while Shabgard's current builder still emits the old nested form. Migrate the builder and run `xray run -test` against generated configs plus Proxy/TUN scenarios before upgrading.

To enable the updater in a release build, set `SHABGARD_UPDATE_CERT_SHA256` before building to the 64-character SHA-256 fingerprint of the Authenticode signer's DER certificate, and sign releases with that same certificate. This pins the certificate itself, not its non-unique Subject or legacy SHA-1 thumbprint. Without it, the updater remains fail-closed and disabled. Set `SHABGARD_PFX` or `SHABGARD_CERT_THUMBPRINT` to sign the build itself.

**Note:** `relay.exe` is not shipped in this source. The Worker/GAS scripts alone are insufficient to run the relay; only add a relay binary from a trusted source with a verifiable hash/signature. Set `RELAY_AUTH_KEY` as a Cloudflare Worker secret (or use Wizard-generated code only in your private account) and keep the same key in Google Apps Script; never publish it in a public repository or issue. `WORKER_URL` must be the exact Worker hostname. `npm run check` is static source validation, not a substitute for testing PowerShell, TUN, Wintun, the installer, or real networks.

## License

© Shabgard — All rights reserved. Personal use, viewing, and downloading are permitted; redistribution, modification, and commercial use require the owner's permission.

Bundled third-party components (Xray-core, sing-box, Wintun, GeoIP data, Tauri) keep their own licenses — see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) and [`LICENSES/`](LICENSES).

</div>
