
## 1.44.6 — Relay probe trusts the relay CA again (no more “رله جواب نداد”)

- The relay decrypts HTTPS with its own CA, which is trusted only by Windows. The app's probe used rustls roots, so it rejected the certificate and reported a working relay as dead. The relay probe now uses plain HTTP through the relay and checks a real 64 KiB transfer.

## 1.44.5 — Relay connect no longer timeouts with “رله بالا نیامد”

- `relay.exe` is a PyInstaller one-file app: it starts a child process that opens port 8085, so the listening PID never matched the PID the app launched. The 25 s wait always expired, the app killed only the launcher, and the relay child stayed alive on 8085. Now a listener owned by our own `relay.exe` counts as ours, and the whole process tree is stopped on error or disconnect.

## 1.44.4 — Relay no longer blocks on an orphaned relay.exe

- If port 8085 is held by a leftover `relay.exe` from a crash or forced exit (our own binary), the app stops it and continues instead of failing with "port 8085 is busy".
- The same orphan cleanup runs at app start, unless the system proxy currently points to the relay.
- Add a unit test for listening-PID parsing from `netstat` output.

## 1.44.3 — Relay settings survive restart and update

- Save the emergency-relay settings (auth key, Worker host, Script IDs) in the app data folder through new `save_relay_settings` / `load_relay_settings` commands. They are loaded again on every start instead of living only in `sessionStorage`.
- Migrate any old `localStorage` relay copy into the durable file before removing it.
- Uninstall/update no longer deletes the whole `%LOCALAPPDATA%\Shabgard` folder; only the bundled `binaries` subfolder is removed, so saved relay settings, previous proxy, test results and VPeeN/WARP state survive updates.
- Update the static source check for the new relay persistence policy.

## 1.44.2 — Core log and test diagnostics

- Fix the "cause from core log" line after a test with no working server: only real core errors (`[Error]`, `ERROR`, `FATAL`, `failed to`) are shown, not warnings or normal `accepted …` lines.
- Clear the core log at the start of every server test so the reported cause cannot come from an earlier test or from the connected session.
- Add a unit test for the error-line filter.

## Build helper update — 1 January 2027

- When NSIS is missing, `build.bat` downloads the official portable NSIS 3.13 archive into `.tools` and verifies its pinned SHA-256 before use. No administrator installation is required.
- Added static checks for the NSIS bootstrap helper and its checksum pin.

## 1.44.1 — Network bootstrap and test reliability

- Bundle pinned Xray, sing-box and Wintun artifacts into Windows release resources; keep verified runtime download as fallback for source/portable builds.
- Raise the per-subscription limit from 12 MiB to 32 MiB, use 8-second connect and 15-second read timeouts with a shared 120-second fetch deadline, and bound concurrent feed downloads to four (with a 128 MiB aggregate cap).
- Emit core-download progress and support cancelling core installation without touching the active VPN session.
- Separate Stop Test from Cancel Connect; stopping a server scan no longer disconnects an active VPN session.
- Abort server testing with an untested sentinel when required Core binaries are missing, rather than recording every candidate as dead. The UI preflights Core availability and asks to install missing Xray/sing-box before it starts the scan.
- Make Test All stop and report a core-status IPC failure instead of swallowing it and proceeding with an invalid test.
- Record core-download progress and cancellation distinctly; cancelling a download or server scan must not disconnect an already active VPN session.
- Add a guided `build.bat` for Windows x64 builds, plus optional SHA-256-verified bundling of the pinned Xray, sing-box and Wintun runtime archives.

<div dir="rtl">

# تغییراتِ شبگرد

## یادداشت ممیزی تکمیلی — ۱ ژانویهٔ ۲۰۲۷

- توقف TUN/Game Boost هنگام Uninstall اکنون از روی پردازه‌های واقعی PowerShell شناسایی می‌شود؛ حذف فقط پس از تأیید پایان cleanup ادامه پیدا می‌کند و در timeout متوقف می‌شود.
- فراخوانی ابزارهای سیستمی در Game Boost و Uninstaller به مسیرهای مطلق System32 محدود شد تا از PATH hijacking جلوگیری شود.
- اعتماد updater از Subject گواهی به fingerprint SHA-256 گواهی DER تغییر کرد؛ بدون pin معتبر updater غیرفعال می‌ماند.
- برآورد فضای Backup هنگام جایگزینی کلیدها اصلاح شد تا مقدار قبلی و جدید دوبار شمرده نشوند.
- بررسی ایستای تازه برای این مسیرها به `npm run check` افزوده شد.


## 1.44.0

### تبِ VPeeN — انتخابِ سرور، پینگ و دو حالتِ اتصال
- **انتخابِ سرور:** فهرستِ سرورهای رایگانِ VeePN (بریتانیا، هلند، فرانسه، آلمان، روسیه، سنگاپور، آمریکا و…) در تبِ VPeeN نمایش داده می‌شود. روی هر کدام کلیک کنی، اتصال از همان سرور می‌شود؛ گزینهٔ «خودکار» هم هست (بهترین منطقه خودکار انتخاب می‌شود).
- **پینگِ واقعی:** کنار هر سرور پینگِ دست‌دهیِ TLS نشان داده می‌شود و با دکمهٔ «تستِ پینگ» دوباره اندازه‌گیری می‌شود. سرورِ بستهٔ نتت ✕ می‌گیرد.
- **حالتِ اتصال:** پراکسیِ سیستم (فقط مرورگر) یا TUN (همهٔ برنامه‌های سیستم). در حالتِ TUN پنجرهٔ ادمین (UAC) می‌آید.
- **پاک‌سازیِ کامل بعد از قطع:** در حالتِ پراکسی پراکسیِ قبلی برگردانده می‌شود (یا اگر مرده بود خاموش می‌شود). در حالتِ TUN آداپتور تونل برداشته می‌شود، مسیرها آزاد و کشِ DNS خالی می‌شود.

## 1.43.0

### تبِ سوم: «VPeeN» (به‌جای Aether)
- تبِ Aether (WARP) برداشته شد و جایش VPeeN آمد: شبکهٔ رایگانِ VeePN (همان شبکهٔ افزونهٔ مرورگر) برای کلِ سیستم، بدونِ اکانت و ثبت‌نام.
- موتورِ VPeeN داخلِ خودِ اپ است (بدونِ پروسهٔ جدا): توکنِ مهمان و فهرستِ سرورها خودکار گرفته می‌شود، پراکسیِ محلیِ HTTP روی ۱۲۷.۰.۰.۱ بالا می‌آید و پراکسیِ سیستم به آن ست می‌شود.
- اگر یک سرور جواب ندهد، سرورِ بعدی امتحان می‌شود؛ اگر یک منطقه از نتِ کاربر بسته باشد، خودکار منطقهٔ بعدی امتحان می‌شود.
- متن‌ها و دکمه‌ها در هر دو زبان (فارسی و انگلیسی) کامل به‌روز شدند.

### فقط یک تب همیشه روشن است
- با روشن‌کردنِ هر تب (سرورها، رله، VPeeN) اتصالِ تبِ قبلی خودکار قطع می‌شود.
- اگر وسطِ اتصال از یک تب به تبِ دیگر بروی و دکمهٔ اتصال را بزنی، مستقیم سوییچ می‌کند (قبلاً باید اول قطع می‌کردی).

## 1.42.0

### رله — چند اکانت گوگل
- در مرحلهٔ ۳ ویزارد می‌توانی چند Script ID بگذاری (هر کدام در یک خط یا با کاما). هر Script ID از یک اکانتِ گوگلِ دیگر است و سهمِ جدا از محدودیتِ روزانه دارد.
- هر سایت به یکی از اکانت‌ها می‌رود و بار بین اکانت‌ها پخش می‌شود. اگر اکانتی تمام شود، رله سراغ اکانتِ بعدی می‌رود.

## 1.41.0

### تبِ جدید «Aether (WARP)»
- اتصال به WARP کلادفلر روی پروتکلِ MASQUE (هستهٔ Rustِ Aether). روی همراه اول کار می‌کند؛ WireGuard معمولی روی همراه اول بسته است.
- دکمهٔ اتصال/قطع در تبِ مخصوص؛ خودش دروازهٔ کلادفلر را پیدا می‌کند و پراکسیِ سیستم را روی آن می‌گذارد.

### رفعِ خرابیِ اینترنت بعد از خاموش‌کردنِ TUN
- `strict_route` در TUN خاموش شد: این گزینه روی ویندوز فیلترهای WFP نصب می‌کرد و گاهی بعد از بستنِ TUN مسدود می‌ماند و اینترنتِ کلِ سیستم قطع می‌شد.
- TUN حالا از داخلِ یک رَپِرِ ادمین بالا می‌آید: وقتِ قطع اول sing-box تمیز بسته می‌شود، بعد صبر می‌کند آداپتورِ Wintun پاک شود و کشِ DNS خالی می‌شود (قبلاً بستنِ اجباری آداپتور/مسیرها را چند ثانیه نگه می‌داشت).

## 1.3.7

### تبِ رله — دیگر گیر نمی‌کنی
- نوارِ تب‌ها به بالای پنل‌ها منتقل شد. قبلاً در DOM بعد از پنلِ رله بود و وقتی تبِ رله باز می‌شد به *پایین* پنجره می‌پرداخت (و در پنجره‌های کوچک از کادر بیرون می‌زد) — همان چیزی که «دیگه نمی‌تونی برگردی به تب اول» را می‌ساخت. حالا در هر دو تب دقیقاً یک‌جا است.
- موقعِ عوض کردنِ تب، اسکرولِ پنلِ تازه از بالا شروع می‌شود (قبلاً ممکن بود وسطِ صفحهٔ رله فرود بیایی).
- خرابیِ احتمالیِ رندرِ لیست دیگر سوئیچِ تب را نمی‌شکند.

## 1.3.6

### برگشتِ تغییرهایی که همه‌چیز را کندتر کرد (TUN)
- **QUIC دیگر بلاک نمی‌شود.** در ۱.۳.۵ قاعدهٔ «ردِ UDP/443» گذاشته شد تا صفحه‌ها سریع‌تر باز شوند؛ نتیجه برعکس شد: یوتیوب/اینستاگرام/گوگل که روی HTTP/3 از تونل خوب کار می‌کردند مجبور شدند به TCP برگردند (کندتر) و مرورگر هم اول چند تلاشِ QUIC می‌کند و معطل می‌ماند. حالا UDP/443 مثلِ بقیهٔ ترافیک از تونل می‌رود.
- **قاعدهٔ `geoip-ir` (دانلودِ rule_set) از مسیرِ TUN حذف شد.** آن قاعده برای هر اتصالِ تازه مجبور بود دامنه را resolve کند تا IP را با ستِ ایران بسنجد؛ یعنی یک DNSِ اضافه روی هر سایت. جایش، دامنه‌های پرکاربردِ ایرانی که `.ir` نیستند (دیجی‌کالا، آپارات، ورزش۳، …) با نامِ دامنه مسیریابی می‌شوند — بدونِ هیچ resolve.
- **`find_process` فقط وقتی روشن می‌شود که لازم باشد** (قاعدهٔ per-app یا زنجیرهٔ Fragment). قبلاً برای همهٔ اتصال‌ها lookupِ جدولِ پروسه انجام می‌شد. قاعدهٔ پروسه‌ایِ دیسکورد هم برداشته شد؛ `final=proxy` همین حالا کلِ ترافیکِ دیسکورد (چت/ویس/اسکرین‌شیر/گیف) را از تونل می‌برد.
- DNSِ دامنه‌های ایرانی در حالتِ بایپس **محلی** می‌ماند تا IPِ درستِ داخلِ کشور بیاید و مسیرِ direct کند نشود.

## 1.3.0

### مصرفِ اینترنت — سقف‌دار شد
- تستِ پس‌زمینه (Listِ «تازه‌ها») **هیچ دانلودی** نمی‌زند؛ فقط پینگ. قبلاً تا اتصال، ۳۰ کانفیگ با دانلودِ کامل تست می‌شدند (~۳۰MB در هر بار).
- سقفِ مصرفِ هر اجرای «تستِ همه»: **۳۲MB**. با تمام‌شدنِ بودجه، بقیهٔ کانفیگ‌ها فقط پینگ می‌گیرند و «مرده» ثبت نمی‌شوند؛ مصرف در لاگ گزارش می‌شود.
- نمونهٔ سرعت‌سنجی: ۵۱۲KB → ۲۵۶KB و تلاشِ دوم ۱MB → ۵۱۲KB (بدترین حالتِ هر کانفیگ نصفِ قبل).
- سرعتِ اندازه‌گیری‌نشده (۰) دیگر در رتبه‌بندی و انتخابِ «بهترین سرور» جریمه نمی‌شود.

### ضدِ DPI — دیگر کانفیگ را قطع نمی‌کند
- Fragment فقط روی کانفیگ‌هایی اعمال می‌شود که آن را پشتیبانی می‌کنند (VLESS/VMess/Trojan/SS روی TCP؛ نه hy2/tuic/wg/anytls و نه mKCP/QUIC).
- **حافظهٔ هر کانفیگ:** اگر اتصال با Fragment شکست بخورد، همان کانفیگ خودکار بدونِ Fragment وصل می‌شود و نتیجه ۷ روز یادش می‌ماند؛ دفعهٔ بعد مستقیم بدونِ Fragment امتحان می‌شود.
- روشن‌کردنِ دکمه روی کانفیگِ ناسازگار، اتصالِ سالمِ فعلی را قطع نمی‌کند.

### سرعت‌سنجی
- سرورهای سریع با **دو استریمِ موازی** سنجیده می‌شوند (رفتارِ واقعیِ مرورگر/استریم) تا عددِ کم‌برآوردشده نباشد.

### کیفیت
- ۶ تستِ خودکار در موتور (`cargo test`): خطِ پایهٔ کانفیگ، پشتیبانیِ Fragment، رتبه‌بندی، **اعتبارسنجیِ همهٔ کانفیگ‌های ساخته‌شده با خودِ `xray -test` و `sing-box check`**، و round-trip حافظهٔ کانفیگ.


## 1.2.0

### تستِ هوشمند
- هر کانفیگ حالا **سه نمونه** می‌گیرد: میانه = پینگ، اختلافِ نمونه‌های گرم = **جیتر**. رتبه‌بندی از «پینگِ خام» به «پینگ + جیتر×۲ + جریمهٔ بی‌سرعتی» تغییر کرد؛ قبلاً یک نمونهٔ خوش‌شانس، سرورِ لرزان را بالای لیست می‌نشاند.
- سه نمونه در **یک پاس** روی همان اتصالِ گرم گرفته می‌شود (قبلاً هر نمونه خودش دو درخواست بود و تا ۶ درخواست برای یک کانفیگ می‌رفت) — تست کندتر نشد، سریع‌تر شد.
- آستانهٔ «سرورِ خوب» ثابت نیست: بعد از ۲۴ نمونهٔ سالم از میانهٔ خودِ نت ساخته می‌شود (۳۰۰–۹۰۰ms). روی نتِ کند لیست خالی نمی‌شود و روی نتِ سریع، سرورِ متوسط «خوب» حساب نمی‌شود.
- **کشِ ۶ ساعته:** سروری که تازه سالم اندازه‌گیری شده دوباره تست نمی‌شود (صرفه‌جویی در دیتا). Shift+کلیک روی «تست همه» = تستِ کامل.
- جیترِ هر سرور در لیست با «±» نشان داده می‌شود.

### failover — اتصالِ خودکار به سرورِ بعدی
- اگر سرور وسطِ جلسه فیلتر شود یا هسته سه بار بمیرد، به‌جای «قطع شد» از کشِ نتایج بهترین سرورِ دیگر انتخاب و بی‌صدا وصل می‌شود (حداکثر یک سوئیچ در ۹۰ ثانیه و فقط نتایجِ کمتر از ۶ ساعت) و رابط خبر می‌دهد.

### رابطِ مینیمال
- تب‌ها حذف شدند: صفحهٔ اصلی فقط «وصل شو» است. «کانفیگ‌ها»، «برنامه‌ها» و «رلهٔ اضطراری» هرکدام یک پنجرهٔ مستقل از تنظیمات (یا دکمهٔ +).
- Fragment / Mux / WARP / تحلیلِ نت پشتِ دکمهٔ «پیشرفته».
- لیستِ هر کشور صفحه‌بندی شد (۴۰ ردیفِ اول + «نمایشِ بیشتر») تا با هزاران کانفیگ DOM سنگین نشود.

### کوچک‌ها
- tooltipِ سینی وضعیت را می‌گوید (متصل/قطع)؛ آیکون همان نشانِ خودِ برنامه می‌ماند.
- دکمهٔ «کپیِ لاگ»؛ لاگِ حافظه از ۳۰۰ به ۱۲۰۰ خط (حذفِ دسته‌ای از ۱۵۰۰).
- سه رشتهٔ ترجمه‌نشده (WireGuard و QR) درست شد؛ یادداشتِ SmartScreen زیرِ بخشِ به‌روزرسانی.

## 1.1.1

### سرعت و گزارشِ درستِ آن
- **عددِ سرعت در تست حالا واقعی است.** نمونهٔ قبلی ۲۵۶KB بود و مخرجِ تقسیم حداقل ۰٫۲ ثانیه حساب می‌شد، پس هیچ سروری نمی‌توانست بیشتر از **۱۲۸۰ KB/s (~۱۰ مگابیت)** نشان دهد — در تستِ A/B هر ۱۰ نمونهٔ متناوب روی دو سرورِ سریع دقیقاً ۱۲۸۰ درآمد. حالا نمونه ۵۱۲KB با مخرجِ واقعی است و همان دو سرور در همان تستِ متناوب **۱۵٬۳۳۲ و ۳٬۰۱۳ KB/s** (میانهٔ ۵ نمونه) اندازه‌گیری شدند؛ یعنی سرورهای سریع دیگر با هم مساوی نمی‌شوند و مرتب‌سازیِ لیست بر اساسِ سرعت معنا پیدا می‌کند.
- کفِ مخرج ۰٫۰۲ ثانیه است و سروری که از ~۴ MB/s سریع‌تر باشد با نمونهٔ ۲ مگابایتی دوباره سنجیده می‌شود: با کفِ ۰٫۰۵ ثانیه هر سرورِ بالای ۱۰ MB/s دوباره روی یک عددِ ثابت (۱۰٬۲۴۰) قفل می‌شد — روی یک نمونهٔ محلیِ سریع تأیید شد (۱۲۸۰ و ۱۰٬۲۴۰ ثابت، در حالی که پهنای‌باندِ واقعی چند ده مگابایت بود).
- اگر یک نمونه «گیر» کند (بار اولِ اتصال چند ثانیه طول بکشد)، یک نمونهٔ ۱ مگابایتی تکرار می‌شود و بهترین عدد نگه داشته می‌شود. سقفِ زمانیِ هر نمونه ۱٫۵s است تا تست کند نشود.
- هم‌زمانیِ ۱۲ دانلودِ موازی بررسی شد و گلوگاه نبود (۴۸۶۹ در برابر ۳۴۹۹–۴۹۱۸ KB/s تک‌دانلود)؛ پس تعدادِ workerها دست‌نخورده ماند.

### امضای دیجیتال
- exe و نصاب حالا با Authenticode امضا می‌شوند (`signtool` + timestamp). گواهی از متغیرهای محیطی خوانده می‌شود (`SHABGARD_PFX`/`SHABGARD_PFX_PASS` یا `SHABGARD_CERT_THUMBPRINT`) و اگر تنظیم نشده باشد بیلد بدونِ امضا ادامه می‌یابد.

### IP خروجی
- ترتیبِ سرویس‌های تشخیصِ IP بر اساسِ زمانِ اندازه‌گیری‌شده عوض شد: `ip-api` (۴۷۰–۶۵۰ms و همراهِ ISP/شهر) اول، بعد `ip.sb`؛ و `trace`ِ کلادفلر به‌عنوانِ راهِ آخر اضافه شد تا اگر آن دو مسدود بودند، IP و کشور باز هم نمایش داده شود. مهلتِ هر سرویس از ۹s به ۶s کم شد.

## 1.1.0

### ضدِ DPI (Fragment)
- Fragment روی مکانیزمِ جدیدِ Xray (`streamSettings.finalmask`) بازنویسی شد. روشِ قبلی (`freedom.fragment` + `noises` + `dialerProxy`) در Xray 26 منسوخ شده بود و با تکه‌های ۱۰–۴۰ بایتی و فاصلهٔ ۵–۱۵ms، هر اتصال را ۲۰۰–۴۰۰ms کندتر می‌کرد.
- Fragment حالا در حالتِ **TUN** هم کار می‌کند: هنگامِ روشن‌بودنِ Fragment، یک xrayِ سبک و بدونِ ادمین جلوی sing-box می‌نشیند و ClientHelloِ اتصالِ سرور را تکه‌تکه می‌کند. اگر این لایه به هر دلیلی بالا نیاید، اپ **بدونِ گیرکردن و بدونِ Fragment** وصل می‌شود و در لاگ هشدار می‌دهد.
- روی پروتکل‌های TCP (VLESS / VMess / Trojan / Shadowsocks) در هر دو حالت فعال است؛ hy2/tuic/wg/anytls لایهٔ ضدفیلترِ خودشان را دارند (obfs، پدینگ، دست‌دهی QUIC) و اپ همین را به کاربر می‌گوید.

### سرعت و تأخیر
- **Mux حالا اختیاری است و پیش‌فرض خاموش**: در تستِ دانلودِ واقعی (۸MB از speed.cloudflare.com، دوبار هر حالت) با Mux کندتر شد — shadowsocks: ۴٫۲۳ در برابر ۴٫۱۴ MB/s، vless+ws: ۴٫۱۵ در برابر ۴٫۱۲ MB/s. با کانفیگ‌های `flow=xtls-rprx-vision` هم Mux اصلاً مجاز نیست (با Mux اتصال قطع شد). اگر «باز شدنِ سریع‌ترِ صفحه‌های پر درخواست» را می‌خواهی، سوئیچِ Mux را روشن کن.
- DNS فقط رکورد A می‌پرسد (`queryStrategy: UseIPv4`).
- شبکهٔ محلی/پرینترها در حالتِ پراکسی هم مستقیم می‌روند (`geoip:private`).
- در hy2/tuic: `sniff` اضافه شد تا hijackِ DNS واقعاً فعال باشد.

### TUN و برنامه‌های ویندوز
- استکِ پیش‌فرضِ TUN از `gvisor` به `mixed` تغییر کرد: TCP با استکِ ویندوز (سریع‌تر) و UDP با gVisor (پایدار برای تماسِ صوتیِ دیسکورد و بازی).
- آمارِ مصرف و سرعت در TUN با `clash_api` فعال شد (قبلاً همیشه ۰ بود).
- `find_process` برای قواعدِ per-app روشن شد.

## 1.0.0
- انتشارِ اول.

</div>

