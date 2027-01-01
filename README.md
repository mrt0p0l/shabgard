<div dir="rtl">

# 🌙 شبگرد — Shabgard

کلاینتِ ضدِ سانسورِ ویندوزی — سریع، سبک، بدونِ حسابِ کاربری.

شبگرد یک اپِ متن‌باز برای دورزدنِ فیلترینگ است: کانفیگ‌های آماده از منابعِ عمومی می‌گیرد، تست می‌کند، و با یک کلیک وصل می‌شود. بدون حسابِ کاربری و آنالیتیکس؛ برای فهرست کانفیگ، تست اتصال/سرعت و اطلاعات IP به سرویس‌های بیرونی درخواست می‌فرستد (جزئیات در بخش حریم خصوصی).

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
- **بلک‌اوت:** رله شخصی از مسیر Google + Cloudflare برای وقتی اینترنت تقریباً قطع است
- **حریم خصوصی:** بدون حساب و آنالیتیکس؛ پاک‌سازیِ لاگِ فعالیت و فایل‌های موقت از داخل برنامه
- **آپدیت خودکار** + دانلود هسته‌ها موقع نصب

## 📥 نصب

1. آخرین `Shabgard_x.x.x_x64-setup.exe` را از [Releases](../../releases) دانلود کن
2. نصب کن (هسته‌های xray/sing-box موقع نصب خودکار دانلود می‌شوند)
3. تمام — دکمه را بزن

## 🛠 عیب‌یابی اینترنت

دکمهٔ «تعمیر اینترنت» اتصال شبگرد را می‌بندد، پراکسی را فقط در صورتِ تطابق با پراکسیِ ثبت‌شدهٔ خودِ شبگرد بازیابی می‌کند و DNS را تازه‌سازی می‌کند. اگر Game Boost ناقص مانده باشد، برای برگرداندن snapshot ذخیره‌شده دسترسی ادمین می‌گیرد. «ریست کامل شبکه» اختیاری است و Winsock/TCP-IP را بازنشانی می‌کند؛ ممکن است تنظیمات IP ثابت یا دستی تغییر کند و ری‌استارت لازم شود.

## 🔒 حریم خصوصی

شبگرد حساب کاربری یا آنالیتیکس ندارد، اما برای کارکردش به سرویس‌های بیرونی وصل می‌شود: دریافت فهرست کانفیگ از منابع عمومی و GitHub/CDN، تست سرعت از Cloudflare، و بررسی IP/ISP/کشور از سرویس‌هایی مانند `api.ip.sb` و `ip-api.com`. این سرویس‌ها می‌توانند IP عمومی و فرادادهٔ درخواست را ببینند. لاگ فعالیتِ سایت‌ها به‌صورت محلی نگه‌داری می‌شود و دکمهٔ پاک‌سازی آن و فایل‌های موقت را حذف می‌کند. خودِ ترافیک VPN نیز از سرور انتخابی عبور می‌کند.

کل سورس باز است؛ خودت می‌توانی چک کنی.

## 🛠 ساخت از سورس

```bash
npm install
npm run tauri build
```

نیازمندی: Node.js 18+، Rust (MSVC)، WebView2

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
- **Blackout relay:** personal relay via Google + Cloudflare when the internet is nearly shut down
- **Privacy:** no account or analytics; in-app cleanup for local activity logs and temporary files
- **Auto-update** + cores downloaded at install time

## Install

Grab the latest setup from [Releases](../../releases), install, done. Cores (xray/sing-box) download during setup automatically.

## Internet troubleshooting

The Repair button disconnects Shabgard, restores the system proxy only when it still matches Shabgard's recorded settings, and refreshes DNS. If Game Boost left system changes behind, it requests elevation to restore the saved rollback snapshot. Full network reset is optional; it resets Winsock/TCP-IP, may affect static/manual IP settings, and requires a Windows restart.

## Privacy

Shabgard has no account system or analytics, but it contacts third-party services to fetch public config lists, run speed tests (Cloudflare), and look up public IP/ISP/country data (including `api.ip.sb` and `ip-api.com`). Those services can see your public IP and request metadata. Website activity is written to a local log; the wipe action removes that log and temporary connection files, while any pending Game Boost rollback snapshot is retained until recovery. VPN traffic itself is routed through the selected server.

Source is open; verify the exact requests yourself.

## Build

```bash
npm install
npm run tauri build
```

Requires: Node.js 18+, Rust (MSVC), WebView2

## License

© Shabgard — All rights reserved. Personal use, viewing, and downloading are permitted; redistribution, modification, and commercial use require the owner's permission.

Bundled third-party components (Xray-core, sing-box, Wintun, GeoIP data, Tauri) keep their own licenses — see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) and [`LICENSES/`](LICENSES).

</div>
