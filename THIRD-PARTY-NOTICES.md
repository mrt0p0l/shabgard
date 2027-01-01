<div dir="rtl">

# اعلانِ نرم‌افزارهای ثالث

شبگرد چند برنامهٔ مستقلِ آزاد را همراهِ خود دارد. هر کدام **بدونِ تغییر** و به‌صورتِ
**پروسهٔ جدا** اجرا می‌شود (کدِ شبگرد با آن‌ها لینک نمی‌شود)؛ متنِ کاملِ لایسنس‌ها در
پوشهٔ [`LICENSES/`](LICENSES) است.

## Xray-core — 26.11.9

- پروانه: **Mozilla Public License 2.0** ([متن](LICENSES/xray-MPL-2.0.txt))
- منبع: https://github.com/XTLS/Xray-core
- کاربرد: موتورِ اتصال و لایهٔ Fragment؛ بایناریِ رسمیِ ویندوز، بدونِ تغییر، به‌عنوانِ پروسهٔ جدا.

## VPeeN — هستهٔ شبکهٔ VeePN

- پروانه: **MIT License** ([متن](LICENSES/vpeen-MIT.txt))
- حقِ نشر: Copyright (c) 2026 SirBNL
- منبع: https://github.com/SirBNL/VPeeN
- کاربرد: منطقِ اتصال به شبکهٔ رایگانِ VeePN (گرفتنِ توکنِ مهمان، فهرستِ سرورها، پراکسیِ HTTPS با CONNECT) در تبِ VPeeN؛ پروتکل و جریانِ کار از این پروژه به Rust پیاده شده است.

## sing-box — 1.13.19

- پروانه: **GNU General Public License v3.0 or later** ([متن](LICENSES/GPL-3.0.txt))
- حقِ نشر: Copyright (C) 2022 by nekohasekai <contact-sagernet@sekai.icu> ([اعلانِ پروژه](LICENSES/sing-box-GPL-3.0.txt))
- منبع: https://github.com/SagerNet/sing-box
- کاربرد: حالتِ TUN و پروتکل‌های hy2/tuic/wireguard؛ بایناریِ رسمیِ ویندوز، بدونِ تغییر، به‌عنوانِ پروسهٔ جدا.
- شرطِ اضافیِ پروانه (GPLv3، بندِ ۷) عیناً:
  > In addition, no derivative work may use the name or imply association with this application without prior consent.

## Wintun — 0.14.1

- پروانه: **Wintun Prebuilt Binaries License** (WireGuard LLC) ([متن](LICENSES/wintun-license.txt))
- حقِ نشر: Copyright (C) 2018-2021 WireGuard LLC
- منبع: https://www.wintun.net/
- کاربرد: درایورِ شبکهٔ مجازی برای حالتِ TUN؛ فایلِ رسمی، بدونِ تغییر.

## دادهٔ GeoIP — `geoip.dat`

- بر پایهٔ داده‌های **GeoIP2/GeoLite2** شرکتِ MaxMind و منابعِ عمومیِ جامعه.
- اعلانِ لازم: *This product includes GeoLite2 data created by MaxMind, available from https://www.maxmind.com*
- کاربرد: قاعده‌های `geoip:private` و مسیریابیِ مستقیمِ شبکهٔ محلی.

## Tauri و کتابخانه‌های Rust

- **Tauri 2** — پروانهٔ دوگانهٔ MIT یا Apache-2.0 — https://github.com/tauri-apps/tauri
- بقیهٔ کتابخانه‌های Rust با پروانه‌های MIT/Apache-2.0/BSD استفاده شده‌اند؛ فهرستِ کامل و
  نسخه‌ها در `src-tauri/Cargo.lock` است.

---

اگر بخشی از این نرم‌افزارها را تغییر دادی، همان تغییر باید زیرِ همان پروانه و همراهِ
سورسِ تغییر‌یافته در دسترس باشد. برای sing-box (GPLv3) انتشارِ بایناری یعنی کاربر باید
بتواند سورسِ همان نسخه را بگیرد؛ لینکِ بالا همان نسخهٔ رسمی و بدونِ تغییر است.

</div>
