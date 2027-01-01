// شبگرد — رابط (فعلاً با داده‌ی نمونه؛ بعداً به هسته‌ی Rust وصل می‌شود)
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
// امنیت: فرار از HTML برای هر داده‌ی نامطمئن (اسمِ کانفیگ از سابِ اینترنتی و…) — جلوی XSS
const esc = (s) => String(s == null ? "" : s).replace(/[&<>"']/g,
  c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

// ---------- زبان (فارسی / English) ----------
let LANG = localStorage.getItem("lang") || "en";
const I18N = {
  fa: {
    off:"قطع", on:"متصل", brand:"شبگرد",
    cfg_title:"کانفیگ‌ها و برنامه‌ها", cfg_open:"کانفیگ‌ها", pa_open:"برنامه‌ها",
    tab_servers:"سرورها", tab_relay:"رلهٔ اضطراری", tab_aether:"VPeeN",
    cfg_note:"کانفیگِ خودت، ساب‌ها، ورود از تلگرام و قاعده‌های هر برنامه — هرکدام یک پنجرهٔ جدا، به‌جای شلوغ‌کردنِ صفحهٔ اصلی.",
    log_copy:"کپیِ لاگ",
    upd_unsigned:"اگر ویندوز هنگامِ نصب هشدارِ SmartScreen داد: More info → Run anyway. (نسخهٔ فعلی امضای تجاری ندارد.)",
    fb_switch:"🔁 سرورِ قبلی از کار افتاد — خودکار روی «{n}» رفتیم",
    cached_skip:"{n} سرور تازه است (کمتر از ۶ ساعت) — Shift+کلیک = تستِ کامل",
    connect:"اتصال", disconnect:"قطع اتصال", connecting:"در حال اتصال…", connected_lbl:"متصل", pickfirst:"اول یک سرور انتخاب کن",
    heroName0:"سروری انتخاب نشده", heroSub0:"یک سرور از لیست انتخاب کن",
    fix_title:"عیب‌یابی", fix_note:"اگر بعد از شبگرد اینترنت قطع شد، «تعمیر اینترنت» تونل را می‌بندد، پراکسیِ قبلی را فقط وقتی هنوز تنظیمِ خودِ شبگرد باشد برمی‌گرداند، کش DNS را خالی می‌کند و اگر Game Boost ناقص مانده باشد برای بازیابیِ دقیق UAC می‌گیرد. پراکسیِ دستیِ جدیدِ شما دست‌نخورده می‌ماند. «ریست کامل» Winsock و پشتهٔ TCP/IP را بازنشانی می‌کند؛ ممکن است IP ثابت یا تنظیمات شبکه را تغییر دهد و ری‌استارت لازم دارد.",
    fix_btn:"تعمیرِ اینترنت", fix_deep:"ریستِ کاملِ شبکه", fix_sure:"برای تأیید دوباره بزن", fix_ok:"✅ تعمیر شد", fix_restart:"✅ انجام شد — ویندوز را ری‌استارت کن",
    fragment:"Fragment — ضدِ DPI (دورزدنِ فیلترینگ)",
    testAll:"تست همه", best:"اتصالِ خودکار به بهترین", search:"جستجو…",
    mc_title:"کانفیگِ خودت", mc_add:"افزودن کانفیگ", mc_added:"کانفیگ‌های اضافه‌شده",
    subs_title:"ساب‌ها (Subscription)", sub_add:"افزودن ساب",
    bo_title:"بلک‌اوت — رله‌ی شخصی", relay_connect:"اتصالِ رله",
    exit_from:"خروج از:", servers_word:"سرور", checking_exit:"در حال بررسیِ محلِ خروج…",
    route_lbl:"مسیریابی:", route_lbl2:"مسیریابی", mode_lbl2:"حالت", route_global:"همه از VPN", route_bypass:"بایپسِ ایران",
    mc_hint:"لینکِ کانفیگ‌ها را بگذار (هر خط یکی):", mc_empty:"هنوز کانفیگی اضافه نکردی", sub_empty:"ساب اضافه نشده", copy:"کپی",
    mc_wg:"یا کلِ کانفیگِ WireGuard را پیست کن (Windscribe / Proton — با اکانتِ خودت)",
    qr_title:"کانفیگِ روز — اسکن با موبایل",
    qr_hint:"با دوربینِ گوشی بخوان تا سرورهای برترِ امروز به آن برسد. (اگر چند لینک است، اولین لینک در QR است — بقیه با دکمهٔ کپی)",
    bo_desc:"وقتی اینترنت تقریباً قطع است، رله از مسیرِ گوگل + کلادفلر تونل می‌زند. یک‌بار طبقِ مراحل بساز، بعد آن را به‌عنوانِ یک VPNِ جدا روشن کن (جدا از لیستِ سرورها).",
    relay_state0:"رله هنوز تنظیم نشده", relay_hint0:"مراحلِ پایین را انجام بده", relay_ready:"رله آماده است", relay_press:"برای اتصال دکمه را بزن", relay_on:"رله متصل (VPNِ جدا)", relay_disconnect:"قطعِ رله",
    wz1_t:"یک کلیدِ امن بساز", wz1_b:"— هر رشته‌ای (این رمزِ بینِ گوگل و کلادفلرِ توست):",
    wz2_t:"Cloudflare Worker بساز", wz2_a:"— برو به", wz2_b:"Workers & Pages Create Worker. یک اسم بده؛ آدرسش می‌شود مثلِ", wz2_c:". آن آدرس را اینجا بگذار:", wz2_code:"کدِ Worker (این را داخلِ ادیتور پیست کن Deploy)",
    wz3_t:"Google Apps Script بساز", wz3_a:"— برو به", wz3_b:"New project. این کدِ آماده (با کلید و آدرسِ خودت پُر شده) را کپی و پیست کن:", wz3_code:"کدِ Code.gs (آماده)", wz3_deploy:"سپس بالا سمتِ راست Deploy New deployment کنارِ «Select type» چرخ‌دنده Web app «Who has access» = Anyone Deploy.", wz3_id:"حالا آدرسی مثلِ …/macros/s/AKfyc…/exec می‌دهد؛ قسمتِ AKfyc… را اینجا بگذار:", wz3_multi:"چند اکانت: هر Script ID را در یک خطِ جدا بگذار. هر اکانتِ گوگل سهمِ جدا از محدودیتِ روزانه دارد.",
    oauth_t:"گوگل یک هشدار نشان می‌دهد", oauth_b:"(چون اپِ شخصیِ خودت است، کاملاً امن است). این مراحل را دنبال کن:", oauth_1:"«Authorize access» اکانتِ جیمیلت را انتخاب کن.", oauth_2:"صفحه‌ی «Google hasn't verified this app» پایین «Advanced» را بزن.", oauth_3:"«Go to … (unsafe)» را بزن.", oauth_4:"در آخر «Continue» / «Allow» را بزن تا اجازه بدهی.",
    wz4_t:"ذخیره و آماده‌سازی:", wz4_save:"ذخیره کن", wz4_note:"بعد از ذخیره، دکمه‌ی «اتصالِ رله» بالا فعال می‌شود.",
    please_wait:"لطفاً صبر کن…", failed:"ناموفق:", run_test_first:"اول «تست همه» را بزن", sub_added:"ساب اضافه شد", copied:"کپی شد", relay_conn_ok:"رله وصل شد", relay_conn_off:"رله قطع شد", gas_fill_first:"اول «کلید» (مرحله ۱) و «آدرسِ Worker» (مرحله ۲) را پر کن…", press_test:"«تست همه» را بزن", loading:"در حال بارگذاری…",
    your_net:"نتِ تو:", frag_on:"Fragment روشن شد", frag_off:"Fragment خاموش شد", copy_fail:"کپی نشد — متن را دستی انتخاب کن", need_key_sid:"کلید (۱) و Script ID (۳) لازم است", relay_saved:"رله ذخیره شد — حالا از دکمه‌ی بالا وصل شو", log_empty:"هنوز چیزی نیست…", fetching_servers:"در حال گرفتنِ سرورها…", fetch_fail:"گرفتن نشد:",
    mode_lbl:"حالت:", mode_proxy:"پراکسیِ سیستم (فقط مرورگر)", mode_tun:"TUN — همه‌ی برنامه‌ها (پیشنهادی)", mode_game:"گیم (کم‌تأخیر)",
    mode_hint_proxy:"فقط مرورگر و برنامه‌هایی که پراکسی را می‌خوانند. دیسکورد (صدا)، بازی‌ها و اپ‌های Store از این راه کار نمی‌کنند — برای آن‌ها TUN را بزن.", mode_hint_tun:"همه‌ی برنامه‌ها (بازی، تلگرام و…) از تونل می‌روند. نیاز به دسترسیِ ادمین (UAC). توجه: تا زمانِ آزمون کامل WFP، kill-switch و جلوگیری از نشت DNS/IPv6 تضمین‌شده نیست.", mode_hint_game:"⚠ عبور از VPN همیشه چند میلی‌ثانیه اضافه می‌کند؛ فقط وقتی پینگ را کم می‌کند که ISP مسیرِ مستقیم را کند کرده باشد (اپ بعدِ اتصال هر دو را می‌سنجد و می‌گوید کدام بهتر است). گیم‌بوست: کاهشِ تأخیر، نگه‌داشتنِ موقتِ آپدیت‌های ویندوز و آزادسازیِ پهنای باند برای بازی (موقعِ قطع همه برمی‌گردد). کلِ ترافیک از تونل؛ نیاز به ادمین (UAC Yes).",
    game_exe_lbl:"بازی‌های محبوب خودکار تشخیص داده و اولویت‌شان بالا می‌رود. اگر بازیت در لیست نبود، اسمِ پروسه‌اش را اینجا بنویس (اختیاری).",
    tun_starting:"در حال بالا آوردنِ تونل… (پنجره‌ی ادمین را تأیید کن)", game_starting:"در حال آماده‌سازیِ حالتِ گیم… (پنجره‌ی ادمین را تأیید کن)", tun_connected:"TUN متصل — کلِ سیستم از تونل", game_connected:"گیم متصل — کلِ سیستم از تونل",
    cancelled:"کنسل شد", cancel_hint:"برای کنسل، دکمه را دوباره بزن",
    stop_test:"توقفِ تست", test_stopped:"تست متوقف شد",
    relay_starting:"در حال بالا آوردنِ رله… (چند ثانیه؛ اولین بار گواهی هم نصب می‌شود)", relay_on_hint:"همه‌ی ترافیکِ مرورگر از رله می‌رود",
    ae_desc:"اتصال به شبکهٔ رایگانِ VeePN (همان شبکهٔ افزونهٔ مرورگر). بدونِ اکانت و ثبت‌نام کار می‌کند؛ سرورها و کلیدها خودکار گرفته می‌شوند. توجه حریم خصوصی: شناسهٔ نصبِ پایدار، نسخهٔ برنامه، نام دستگاه و منطقهٔ زمانی برای APIهای VeePN ارسال می‌شود؛ توکن و اطلاعات ورود سرور نیز فعلاً به‌صورت متنِ ساده در پروفایل ویندوز ذخیره می‌شوند.",
    ae_state0:"VPeeN آماده است", ae_hint0:"برای اتصال دکمه را بزن", ae_connect:"اتصال VPeeN", ae_disconnect:"قطعِ VPeeN",
    ae_on:"VPeeN متصل است", ae_on_hint:"همه‌ی ترافیکِ مرورگر از VPeeN می‌رود",
    ae_starting:"در حال گرفتنِ سرور از VeePN… (چند ثانیه)", ae_conn_ok:"VPeeN وصل شد", ae_conn_off:"VPeeN قطع شد",
    ae_note:"بارِ اول چند ثانیه طول می‌کشد (گرفتنِ توکن و سرورها از VeePN). اگر سرورِ فعلی جواب ندهد، خودکار سرورِ بعدی امتحان می‌شود. حالتِ TUN دسترسی ادمین می‌خواهد؛ توجه: تا زمانِ تکمیل و آزمونِ WFP، kill-switch و جلوگیریِ کامل از نشت DNS/IPv6 تضمین‌شده نیست.",
    ae_mode_lbl:"حالتِ اتصال", ae_mode_proxy:"پراکسیِ سیستم (فقط مرورگر)", ae_mode_tun:"TUN — همه‌ی برنامه‌ها",
    ae_servers:"سرورها", ae_auto:"خودکار (بهترین منطقه)", ae_ping_btn:"تستِ پینگ", ae_pinging:"در حال تستِ پینگ…",
    ae_loc_hint:"یک سرور انتخاب کن (اگر هیچ‌کدام را انتخاب نکنی، خودکار بهترین منطقه انتخاب می‌شود). دابل‌کلیک = اتصال.",
    ae_locs_fail:"فهرستِ سرورها گرفته نشد — اینترنت یا فیلتر را چک کن", ae_ping_fail:"✕",
    ae_tun_on_hint:"همه‌ی برنامه‌ها از VPeeN می‌روند (TUN)",
    matching_net:"در حال تطبیق با نتِ تو…", matched_n:"{n} کانفیگِ مناسبِ نتِ تو از {all} تا (صرفه‌جویی در دیتا)",
    applied:"اعمال شد", not_applied:"اعمال نشد", mux_on:"Mux روشن شد — صفحه‌های پر درخواست سریع‌تر باز می‌شوند (دانلود کمی کندتر)", mux_off:"Mux خاموش شد — بهترین حالت برای دانلود و استریم", frag_no_effect:"این پروتکل خودش لایه‌ی ضدفیلتر دارد (obfs/پدینگ/دست‌دهی QUIC)؛ Fragment روی آن اثری ندارد. Fragment روی VLESS/VMess/Trojan/SS کار می‌کند.", conn_lost:"اتصال قطع شد — دوباره وصل شو",
    an_title:"تحلیلِ نت", an_hint:"می‌فهمد نتِ تو چطور فیلتر شده و چه نوع کانفیگی رویش بهتر کار می‌کند.",
    an_running:"در حال تحلیلِ نت… (چند ثانیه)", an_yes:"پاسخ داد", an_no:"در این آزمون پاسخی نبود", an_unknown:"هنوز آزمایش نشده",
    an_udp:"پاسخ DNS روی UDP/53", an_quic:"QUIC (پورت ۴۴۳ روی UDP)", an_sni:"ناهنجاری TLS بین دامنه‌ها",
    an_clean:"ناهنجاری دیده نشد", an_dpi:"احتمالِ فیلترِ دامنه‌ای", an_dns:"پاسخ خصوصی/مشکوک DNS", an_poisoned:"مشکوک",
    an_cdn:"دسترسی به کلادفلر", an_ports:"پورت‌های باز", an_advice:"نتیجه برای تو:",
    adv_udp_confirmed:"DNS روی UDP و دست‌دهی واقعی QUIC هر دو پاسخ دادند؛ با این حال سرور Hysteria2/TUIC موردنظرت را جداگانه تست کن.",
    adv_udp_limited:"DNS روی UDP پاسخ داد ولی آزمون QUIC شکست خورد؛ Hysteria2/TUIC ممکن است روی این مسیر مشکل داشته باشند.",
    adv_udp_blocked:"UDP بسته است hysteria2/tuic کار نمی‌کند؛ فقط کانفیگ‌های TCP (reality یا ws-tls).",
    adv_udp_unverified:"آزمون DNS روی UDP پاسخی نگرفت؛ این به‌تنهایی ثابت نمی‌کند UDP یا همهٔ پروتکل‌های UDP بسته‌اند. سرور را جداگانه تست کن.",
    adv_udp_dns_only:"فقط DNS روی UDP/53 پاسخ داد؛ این، بازبودن UDP برای QUIC یا Hysteria2/TUIC را ثابت نمی‌کند. سرور واقعی را تست کن.",
    adv_sni_anomaly:"TLS به Cloudflare موفق شد ولی به YouTube نه؛ این فقط نشانهٔ احتمالی فیلتر دامنه‌ای است و ممکن است از DNS یا اختلال همان میزبان هم باشد.",
    adv_dns_suspect:"DNS سیستم برای یک دامنهٔ عمومی، IP خصوصی/رزروشده برگرداند. این می‌تواند از فیلتر DNS، captive portal یا DNS محلی باشد؛ به‌تنهایی اثبات مسمومیت نیست.",
    adv_no_443:"پورت ۴۴۳ مستقیم بسته است کانفیگ روی پورت‌های دیگر (۸۰/۸۰۸۰/۲۰۵۳) را امتحان کن.",
    adv_cdn_ok:"IPهای کلادفلر جواب می‌دهند کانفیگ‌های CDN/Worker روی نتت خوب کار می‌کنند.",
    bw_now:"مصرفِ لحظه‌ای", bw_cap:"ظرفیتِ خطِ تو: ↓{d} / ↑{u} مگابیت", bw_cap_none:"برای اندازه‌گیریِ ظرفیت، دکمه‌ی صاعقه را بزن",
    bw_testing:"در حال اندازه‌گیریِ سرعت…", bw_done:"سرعتِ خطِ تو: ↓{d} ↑{u} مگابیت/ثانیه", bw_need_conn:"اول وصل شو",
    mc_added_n:"کانفیگ اضافه شد", mc_none:"چیزی برای افزودن نبود", wg_bad:"کانفیگِ WireGuard خوانده نشد",
    tg_import_title:"وارد کردن از تلگرام / متن", tg_import_hint:"متنِ یک پیامِ تلگرام (یا هر متنی که لینکِ کانفیگ دارد) را اینجا پیست کن — همهٔ لینک‌های vless/vmess/… خودکار استخراج می‌شوند.", tg_extract:"استخراج و افزودن", tg_found:"{n} لینکِ کانفیگ پیدا و افزوده شد", tg_none:"لینکِ کانفیگی پیدا نشد",
    adv_direct:"مستقیم {d}ms · از تونل {t}ms → برای این بازی مستقیم بهتر است (گیم‌مود را خاموش کن یا از «بایپسِ ایران» استفاده کن)",
    adv_tunnel:"مستقیم {d}ms · از تونل {t}ms → تونل بهتر است (ISP مسیرِ مستقیم را کند کرده)",
    adv_same:"مستقیم {d}ms · از تونل {t}ms → تقریباً یکسان",
    exit_iran_warn:"⚠ خروجی داخلِ ایران است — فیلترشکنی نمی‌شود:",
    t_conn:"اتصال", t_lat:"تأخیر", t_srv:"سرورها", t_act:"فعالیتِ اینترنت", ms:"ms",
    up:"آپلود", down:"دانلود", act_empty:"هنوز سایتی باز نشده", act_off:"برای دیدنِ فعالیت وصل شو",
    set_apps:"اپ‌های ویندوز", uwp_fix:"بازکردنِ اپ‌های ویندوز", uwp_restore:"بازگردانی معافیت‌های اضافه‌شده",
    uwp_note:"این کار برای همهٔ بسته‌های Appx فعلی معافیت loopback می‌سازد و محدودیت جداسازی شبکهٔ AppContainer را برای آن‌ها کاهش می‌دهد. فقط موارد جدید ثبت می‌شوند و با دکمهٔ بازگردانی حذف می‌شوند. فقط در صورت نیاز اجرا کن؛ نیاز به ادمین دارد.",
    uwp_working:"در حال بازکردن اپ‌های ویندوز… پنجرهٔ ادمین را تأیید کن", uwp_done:"✅ معافیت‌های جدید ثبت شد؛ Store را دوباره باز کن",
    uwp_restore_working:"در حال بازگردانی معافیت‌های شبگرد…", uwp_restore_done:"✅ معافیت‌هایی که شبگرد اضافه کرده بود حذف شدند",
    set_start:"شروعِ خودکار", set_start_lbl:"با روشن شدنِ ویندوز اجرا شود (در سینی)",
    start_on:"شروعِ خودکار روشن شد", start_off:"شروعِ خودکار خاموش شد",
    set_title:"تنظیمات", set_theme:"ظاهر", set_lang:"زبان", set_openlog:"نمایشِ لاگ", theme_set:"ظاهر عوض شد:",
    isp_pick:"نتِ خودت را انتخاب کن", isp_pick_hint:"تشخیصِ خودکار گاهی اشتباه می‌کند (مثلاً سامانتل روی خطِ رایتل است). نتِ درستت را بزن:", log_title:"لاگِ پشت‌صحنه", ready:"آماده",
    priv_title:"حریم خصوصی",
    priv_note:"شبگرد حساب و آنالیتیکس ندارد، اما برای دریافتِ کانفیگ، تستِ سرعت و تشخیصِ IP/کشور به سرویس‌های بیرونی وصل می‌شود؛ آن سرویس‌ها IP عمومی و اطلاعاتِ درخواست را می‌بینند. تاریخچهٔ سایت‌ها و داده‌های رابط با پاک‌سازی حذف می‌شوند؛ فایل‌های بازیابیِ Game Boost و معافیت‌های UWP تا زمانِ بازگردانی نگه داشته می‌شوند.",
    priv_wipe:"پاک‌کردنِ داده‌های من", priv_done:"🧹 پاک شد — {n} فایل ({kb} KB)",
    upd_title:"به‌روزرسانی", upd_latest:"شبگرد {v} — به‌روز است ✅",
    upd_available:"نسخهٔ جدید {v} موجود است", upd_install:"دانلود و نصب",
    upd_downloading:"در حال دانلود… (چند دقیقه)", upd_check_fail:"بررسیِ به‌روزرسانی ناموفق (اینترنت؟)",
    tools_title:"ابزارهای گیمینگ", tools_note:"فیکسِ دیسکورد، شتاب‌دهندهٔ دانلود، تستِ نشتِ DNS — با یک کلیک.", discord_fix:"فیکسِ دیسکورد (صدا)", dl_accel:"شتاب‌دهندهٔ دانلود", dns_test:"تستِ نشتِ DNS", data_title:"پشتیبان / بازیابی", data_note:"پشتیبان شامل تنظیمات WebView، لینک‌های اشتراک و کانفیگ‌های دستی است؛ ممکن است لینک‌ها حاوی توکن و رمز سرور باشند، پس مثل رمز نگهش دار. کلید Relay و فایل‌های داخلی WARP/VPeeN داخلش نیستند. بازیابی با تنظیمات فعلی ادغام می‌شود.", export_btn:"خروجی (Export)", import_btn:"ورودی (Import)",
    pa_title:"کنترلِ برنامه‌ها",
    pa_hint:"برای هر برنامه یک حالت انتخاب کن: از تونل، مستقیم، یا بلاک.",
    pa_proxy:"از تونل", pa_direct:"مستقیم", pa_block:"بلاک", pa_gaming_applied:"{n} برنامهٔ گیمینگ به «از تونل» تنظیم شد — برای واقعی‌شدن، حالتِ TUN/گیم را روشن کن",
    pa_tun_ok:"حالتِ TUN روشن است — قاعده‌ها همین حالا اعمال می‌شوند.",
    pa_tun_missing:"در پراکسیِ سیستم نمی‌شود هر برنامه را جدا کرد: ویندوز نامِ برنامه را به هسته نمی‌دهد، پس «مستقیم/بلاک» بی‌اثر است. برای اینکه مثلاً کروم از تونل و بقیه مستقیم بروند، حالت را TUN کن.",
    pa_tun_btn:"رفتن به TUN", pa_tun_ready:"حالتِ TUN انتخاب شد — دکمهٔ اتصال را بزن",
    pap_search:"جستجوی برنامه…", pap_scan:"اسکنِ سیستم", pap_gaming:"پیش‌فرضِ گیمینگ", pap_all:"همه", pap_run:"در حال اجرا", pap_mine:"قاعده‌های من",
    pap_system:"سیستم", pap_tunnel_n:"{n} از تونل", pap_direct_n:"{n} مستقیم", pap_block_n:"{n} بلاک", pap_total:"{n} برنامه",
    pap_empty:"برای دیدنِ همهٔ برنامه‌های سیستم، «اسکنِ سیستم» را بزن", pap_none:"چیزی پیدا نشد",
    pap_scanning:"در حال خواندنِ برنامه‌های سیستم…", pap_found:"{n} برنامه پیدا شد — برای هرکدام حالت را انتخاب کن",
    pap_more:"نمایشِ بیشتر", pap_bad:"نام نامعتبر — مثال: chrome.exe یا مسیرِ کامل",
  },
  en: {
    off:"Off", on:"Connected", brand:"Shabgard",
    cfg_title:"Configs & apps", cfg_open:"Configs", pa_open:"Apps",
    tab_servers:"Servers", tab_relay:"Emergency relay", tab_aether:"VPeeN",
    cfg_note:"Your own config, subscriptions, Telegram import and per-app rules — each in its own window instead of crowding the main screen.",
    log_copy:"Copy log",
    upd_unsigned:"If Windows shows a SmartScreen warning during install: More info → Run anyway. (This build has no commercial signature.)",
    fb_switch:"🔁 The previous server died — switched to “{n}” automatically",
    cached_skip:"{n} servers are fresh (<6h old) — Shift+click for a full test",
    connect:"Connect", disconnect:"Disconnect", connecting:"Connecting…", connected_lbl:"Connected", pickfirst:"Pick a server first",
    heroName0:"No server selected", heroSub0:"Pick a server from the list",
    fragment:"Fragment — anti-DPI (bypass filtering)",
    testAll:"Test all", best:"Auto-connect to best", search:"Search…",
    mc_title:"Your config", mc_add:"Add config", mc_added:"Added configs",
    subs_title:"Subscriptions", sub_add:"Add sub",
    bo_title:"Blackout — personal relay", relay_connect:"Connect relay",
    exit_from:"Exit from:", servers_word:"servers", checking_exit:"Checking exit location…",
    route_lbl:"Routing:", route_lbl2:"Routing", mode_lbl2:"Mode", route_global:"All via VPN", route_bypass:"Bypass Iran",
    mc_hint:"Paste config links (one per line):", mc_empty:"No configs added yet", sub_empty:"No subscriptions added", copy:"Copy",
    mc_wg:"Or paste a whole WireGuard config (Windscribe / Proton — your own account)",
    qr_title:"Config of the day — scan with your phone",
    qr_hint:"Scan with your phone camera to load today's top servers. (With several links only the first goes into the QR — copy the rest.)",
    bo_desc:"When the internet is nearly down, the relay tunnels via Google + Cloudflare. Set it up once, then turn it on as a separate VPN (separate from the server list).",
    relay_state0:"Relay not set up yet", relay_hint0:"Do the steps below", relay_ready:"Relay is ready", relay_press:"Press the button to connect", relay_on:"Relay connected (separate VPN)", relay_disconnect:"Disconnect relay",
    wz1_t:"Make a secret key", wz1_b:"— any string (your secret between Google and Cloudflare):",
    wz2_t:"Create a Cloudflare Worker", wz2_a:"— go to", wz2_b:"Workers & Pages Create Worker. Give it a name; its address looks like", wz2_c:". Put that address here:", wz2_code:"Worker code (paste into the editor Deploy)",
    wz3_t:"Create a Google Apps Script", wz3_a:"— go to", wz3_b:"New project. Copy & paste this ready code (filled with your key and address):", wz3_code:"Code.gs (ready)", wz3_deploy:"Then top-right Deploy New deployment gear next to Select type Web app Who has access = Anyone Deploy.", wz3_id:"It gives an address like …/macros/s/AKfyc…/exec; put the AKfyc… part here:", wz3_multi:"Multiple accounts: put each Script ID on its own line. Each Google account has its own daily quota.",
    oauth_t:"Google shows a warning", oauth_b:"(it is your own personal app, completely safe). Follow these steps:", oauth_1:"Authorize access pick your Gmail account.", oauth_2:"On the Google hasn't verified this app page click Advanced at the bottom.", oauth_3:"Click Go to … (unsafe).", oauth_4:"Finally click Continue / Allow to grant access.",
    wz4_t:"Save & prepare:", wz4_save:"Save", wz4_note:"After saving, the Connect relay button above becomes active.",
    please_wait:"Please wait…", failed:"Failed:", run_test_first:"Run Test all first", sub_added:"Subscription added", copied:"Copied", relay_conn_ok:"Relay connected", relay_conn_off:"Relay disconnected", gas_fill_first:"Fill the key (step 1) and Worker address (step 2) first…", press_test:"press Test all", loading:"Loading…",
    your_net:"Your net:", frag_on:"Fragment enabled", frag_off:"Fragment disabled", copy_fail:"Copy failed — select the text manually", need_key_sid:"Key (1) and Script ID (3) required", relay_saved:"Relay saved — now connect from the button above", log_empty:"Nothing yet…", fetching_servers:"Fetching servers…", fetch_fail:"Fetch failed:",
    mode_lbl:"Mode:", mode_proxy:"System proxy (browser only)", mode_tun:"TUN — all apps (recommended)", mode_game:"Game (low latency)",
    mode_hint_proxy:"Only the browser and proxy-aware apps. Discord voice, games and Store apps will NOT work this way — use TUN for those.", mode_hint_tun:"All apps (games, Telegram, …) go through the tunnel. Needs admin (UAC). Note: a fail-closed kill switch and complete DNS/IPv6 leak protection are not guaranteed until Windows WFP handling is fully tested.", mode_hint_game:"Lowest ping and packet-loss for gaming; all traffic via the tunnel. Needs admin (UAC Yes). Find the best server with Test all.",
    tun_starting:"Bringing up the tunnel… (accept the admin prompt)", game_starting:"Preparing Game mode… (accept the admin prompt)", tun_connected:"TUN connected — whole system via tunnel", game_connected:"Game connected — whole system via tunnel", game_exe_lbl:"Popular games are auto-detected and prioritized. If yours isn't listed, add its process name here (optional).",
    cancelled:"Cancelled", cancel_hint:"Press the button again to cancel",
    stop_test:"Stop test", test_stopped:"Test stopped",
    relay_starting:"Bringing up the relay… (a few seconds; first run also installs the certificate)", relay_on_hint:"All browser traffic goes through the relay",
    ae_desc:"Connect to the free VeePN network (the same network the browser extension uses). No account or sign-up is needed. Privacy notice: a persistent installation ID, app version, device name and time zone are sent to VeePN APIs; the access token and temporary server credentials are currently stored in plaintext in your Windows user profile.",
    ae_state0:"VPeeN is ready", ae_hint0:"Press the button to connect", ae_connect:"Connect VPeeN", ae_disconnect:"Disconnect VPeeN",
    ae_on:"VPeeN connected", ae_on_hint:"All browser traffic goes through VPeeN",
    ae_starting:"Fetching a server from VeePN… (a few seconds)", ae_conn_ok:"VPeeN connected", ae_conn_off:"VPeeN disconnected",
    ae_note:"The first run takes a few seconds (fetching the token and servers from VeePN). If the current server fails, the next server is tried automatically. TUN needs admin/UAC. Note: until Windows WFP handling is fully tested, a fail-closed kill switch and complete DNS/IPv6 leak protection are not guaranteed.",
    ae_mode_lbl:"Connection mode", ae_mode_proxy:"System proxy (browser only)", ae_mode_tun:"TUN — all apps",
    ae_servers:"Servers", ae_auto:"Auto (best region)", ae_ping_btn:"Test ping", ae_pinging:"Testing ping…",
    ae_loc_hint:"Pick a server (if none is picked, the best region is chosen automatically). Double-click = connect.",
    ae_locs_fail:"Could not fetch the server list — check your internet/filter", ae_ping_fail:"✕",
    ae_tun_on_hint:"All apps go through VPeeN (TUN)",
    matching_net:"Matching to your network…", matched_n:"{n} configs match your network out of {all} (saves data)",
    applied:"applied", not_applied:"not applied", mux_on:"Mux on — request-heavy pages open faster (downloads a bit slower)", mux_off:"Mux off — best for downloads and streaming", frag_no_effect:"This protocol has its own anti-DPI layer (obfs/padding/QUIC handshake) — Fragment has no effect on it. Fragment works on VLESS/VMess/Trojan/SS.", conn_lost:"Connection lost — connect again",
    an_title:"Network analysis", an_hint:"Finds out how your network is filtered and which config types work best on it.",
    an_running:"Analyzing your network… (a few seconds)", an_yes:"Responded", an_no:"No response in this test", an_unknown:"Not tested yet",
    an_udp:"DNS response on UDP/53", an_quic:"QUIC (UDP port 443)", an_sni:"Domain-specific TLS anomaly",
    an_clean:"No anomaly detected", an_dpi:"Possible domain filtering", an_dns:"Private / suspicious DNS answer", an_poisoned:"Suspicious",
    an_cdn:"Cloudflare reachable", an_ports:"Open ports", an_advice:"What this means for you:",
    adv_udp_confirmed:"DNS over UDP and a real QUIC handshake both responded; still test the actual Hysteria2/TUIC server you plan to use.",
    adv_udp_limited:"DNS over UDP responded but the QUIC test failed; Hysteria2/TUIC may have trouble on this path.",
    adv_udp_blocked:"UDP is blocked hysteria2/tuic won't work; use TCP configs only (reality or ws-tls).",
    adv_udp_unverified:"The UDP DNS probe got no response; that alone does not prove UDP or all UDP protocols are blocked. Test a real server individually.",
    adv_udp_dns_only:"Only DNS on UDP/53 responded; this does not prove QUIC or Hysteria2/TUIC will work. Test the actual server.",
    adv_sni_anomaly:"TLS to Cloudflare worked but TLS to YouTube did not. This is only a possible domain-filtering signal; DNS or a host-specific outage can produce the same result.",
    adv_dns_suspect:"System DNS returned a private or reserved IP for a public domain. This may indicate DNS filtering, a captive portal, or local DNS policy; it does not prove poisoning.",
    adv_no_443:"Port 443 is blocked directly try configs on other ports (80/8080/2053).",
    adv_cdn_ok:"Cloudflare IPs respond CDN/Worker configs work well on your network.",
    bw_now:"Live usage", bw_cap:"Your line: ↓{d} / ↑{u} Mb/s", bw_cap_none:"Press the bolt to measure your line speed",
    bw_testing:"Measuring speed…", bw_done:"Your line: ↓{d} ↑{u} Mb/s", bw_need_conn:"Connect first",
    mc_added_n:"config(s) added", mc_none:"Nothing to add", wg_bad:"Could not read the WireGuard config",
    tg_import_title:"Import from Telegram / text", tg_import_hint:"Paste a Telegram message (or any text containing config links) — all vless/vmess/… links are extracted automatically.", tg_extract:"Extract & add", tg_found:"{n} config link(s) found and added", tg_none:"No config links found",
    adv_direct:"Direct {d}ms · via VPN {t}ms → direct is better for this game (turn Game mode off, or use Bypass Iran)",
    adv_tunnel:"Direct {d}ms · via VPN {t}ms → the tunnel is better (your ISP throttles the direct path)",
    adv_same:"Direct {d}ms · via VPN {t}ms → about the same",
    exit_iran_warn:"⚠ Exit is inside Iran — not bypassing:",
    t_conn:"Connection", t_lat:"Latency", t_srv:"Servers", t_act:"Internet activity", ms:"ms",
    up:"Upload", down:"Download", act_empty:"Nothing opened yet", act_off:"Connect to see activity",
    fix_title:"Troubleshooting", fix_note:"If internet breaks after Shabgard, Repair disconnects the tunnel, restores the previous proxy only while the system proxy is still the one Shabgard set, flushes DNS, and requests admin permission only when leftover Game Boost changes need recovery. A proxy you changed manually is left untouched. Full reset resets Winsock and TCP/IP; it may change static IP or manual network settings, and Windows restart is required.",
    fix_btn:"Repair internet", fix_deep:"Full network reset", fix_sure:"Click again to confirm", fix_ok:"✅ Repaired", fix_restart:"✅ Done — restart Windows",
    set_apps:"Windows apps", uwp_fix:"Allow Windows apps", uwp_restore:"Restore added exemptions",
    uwp_note:"This adds loopback exemptions for all currently installed Appx packages, reducing their AppContainer network isolation. Shabgard tracks only entries it newly adds and can remove those exact entries with Restore. Use only when needed; Administrator access is required.",
    uwp_working:"Allowing Windows apps… accept the admin prompt", uwp_done:"✅ New exemptions added — reopen the Store",
    uwp_restore_working:"Restoring Shabgard loopback exemptions…", uwp_restore_done:"✅ Loopback exemptions added by Shabgard were removed",
    set_start:"Startup", set_start_lbl:"Launch when Windows starts (to tray)",
    start_on:"Autostart enabled", start_off:"Autostart disabled",
    set_title:"Settings", set_theme:"Appearance", set_lang:"Language", set_openlog:"Show log", theme_set:"Theme:",
    isp_pick:"Pick your network", isp_pick_hint:"Auto-detection is sometimes wrong (e.g. SamanTel runs on Rightel's network). Pick your real network:", log_title:"Backstage log", ready:"Ready",
    priv_title:"Privacy",
    priv_note:"Shabgard has no account system or analytics, but it contacts third-party services for public config lists, speed tests, and IP/country lookup. Those services can see your public IP and request metadata. Website activity and UI data can be wiped; pending Game Boost rollback data and UWP loopback recovery records are retained until restored.",
    priv_wipe:"Wipe my data", priv_done:"🧹 Wiped — {n} files ({kb} KB)",
    upd_title:"Updates", upd_latest:"Shabgard {v} — up to date ✅",
    upd_available:"New version {v} available", upd_install:"Download & install",
    upd_downloading:"Downloading… (a few minutes)", upd_check_fail:"Update check failed (offline?)",
    tools_title:"Gaming tools", tools_note:"Discord fix, download accelerator, DNS leak test — one click.", discord_fix:"Discord voice fix", dl_accel:"Download accelerator", dns_test:"DNS leak test", data_title:"Backup / Restore", data_note:"The backup includes WebView preferences, subscription URLs and manual configs; these may contain server passwords or tokens, so protect the file like a password. Relay credentials and WARP/VPeeN runtime files are excluded. Restore merges with current settings.", export_btn:"Export", import_btn:"Import",
    pa_title:"Per-app control",
    pa_hint:"Pick a mode for each app: via tunnel, direct, or blocked.",
    pa_proxy:"via tunnel", pa_direct:"direct", pa_block:"block", pa_gaming_applied:"{n} gaming apps set to via-tunnel — turn on TUN/Game mode for them to actually use it",
    pa_tun_ok:"TUN mode is on — your rules are applied right now.",
    pa_tun_missing:"Per-app routing can't work in system-proxy mode: Windows doesn't give the core the process name, so direct/block do nothing. Switch to TUN to route e.g. Chrome direct while the rest goes through the tunnel.",
    pa_tun_btn:"Switch to TUN", pa_tun_ready:"TUN mode selected — press Connect",
    pap_search:"Search apps…", pap_scan:"Scan system", pap_gaming:"Gaming defaults", pap_all:"All", pap_run:"Running", pap_mine:"My rules",
    pap_system:"System", pap_tunnel_n:"{n} via tunnel", pap_direct_n:"{n} direct", pap_block_n:"{n} blocked", pap_total:"{n} apps",
    pap_empty:"Press Scan system to list every app installed on this PC", pap_none:"Nothing found",
    pap_scanning:"Reading the system's apps…", pap_found:"{n} apps found — pick a mode for each",
    pap_more:"Show more", pap_bad:"Invalid — e.g. chrome.exe or a full path",
  },
};
const t = (k) => (I18N[LANG] && I18N[LANG][k]) || I18N.fa[k] || k;

// ══════════════════════════════════════════════════════════════════════════
//  تم‌ها — ۷ ظاهر، از «تنظیمات» قابلِ تعویض. فقط متغیرهای CSS عوض می‌شود.
// ══════════════════════════════════════════════════════════════════════════
const THEMES = [
  { id:"linear",   fa:"لینیر (تیره)",   en:"Linear Dark",         c:["#5E6AD2","#25c26e","#0a0a0f"] },
  { id:"brutal",   fa:"بروتالیسم",       en:"Neo-Brutalism",       c:["#ffe14d","#7bf59a","#f3f0e7"] },
  { id:"bento",    fa:"بنتو",            en:"Bento Grid",          c:["#4f8cff","#2ecc71","#0e1014"] },
  { id:"oled",     fa:"سوئیسی (OLED)",   en:"OLED Swiss",          c:["#ffffff","#00e07a","#000000"] },
  { id:"clay",     fa:"کِلِی نرم",       en:"Soft Clay",           c:["#8b7bff","#71e8ad","#1c1b2e"] },
  { id:"material", fa:"متریال",          en:"Material Expressive", c:["#d0bcff","#9ff2c0","#14131a"] },
  { id:"tactile",  fa:"تکتایل (رامس)",   en:"Tactile / Rams",      c:["#e2571f","#1d6b3f","#d8d5cd"] },
];
const THEME_DEFAULT = "linear";
const curTheme = () => localStorage.getItem("theme") || THEME_DEFAULT;
function applyTheme(id) {
  if (!THEMES.some(x => x.id === id)) id = THEME_DEFAULT;
  document.documentElement.setAttribute("data-theme", id);
  localStorage.setItem("theme", id);
  renderThemeGrid();
}
function renderThemeGrid() {
  const g = document.querySelector("#themeGrid"); if (!g) return;
  const cur = curTheme();
  g.innerHTML = THEMES.map(x => `
    <button class="th ${x.id === cur ? "on" : ""}" data-theme-id="${esc(x.id)}">
      <span class="th-prev" style="background:${esc(x.c[2])}">
        <span class="th-dot" style="background:${esc(x.c[1])}"></span>
        <span class="th-bar" style="background:${esc(x.c[0])}"></span>
      </span>
      <span class="th-name">${esc(LANG === "fa" ? x.fa : x.en)}</span>
    </button>`).join("");
  g.querySelectorAll(".th").forEach(b => b.onclick = () => {
    applyTheme(b.getAttribute("data-theme-id"));
    status(t("theme_set") + " " + b.querySelector(".th-name").textContent);
  });
}
applyTheme(curTheme());

const bypassNow = () => (localStorage.getItem("route") || "bypass") === "bypass";
// Mux پیش‌فرض خاموش است: در تستِ دانلودِ واقعی (۸MB) با Mux کندتر شد (۴٫۱۴ در برابر ۴٫۲۳ MB/s)
const muxNow = () => localStorage.getItem("mux") === "1";
const fragNow = () => localStorage.getItem("frag") === "1";
// حالتِ اتصال: proxy (پیش‌فرض) / tun / game
const connMode = () => localStorage.getItem("mode") || "proxy";

function updateModeHint() {
  const h = $("#modeHint"); if (!h) return;
  const m = connMode();
  h.textContent = m === "tun" ? t("mode_hint_tun") : m === "game" ? t("mode_hint_game") : t("mode_hint_proxy");
  // فیلدِ اسمِ بازی فقط در حالتِ گیم
  const row = $("#gameExeRow");
  if (row) {
    row.style.display = m === "game" ? "flex" : "none";
    const inp = $("#gameExe"); if (inp) inp.value = localStorage.getItem("game_exe") || "";
    const lbl = $("#gameExeLbl"); if (lbl) lbl.textContent = t("game_exe_lbl");
  }
}

// نامِ کشورها (دو-زبانه) — کدِ کشور از remarkِ کانفیگ استخراج می‌شود
const CC_NAMES = {
  DE:{fa:"آلمان",en:"Germany"}, NL:{fa:"هلند",en:"Netherlands"}, FR:{fa:"فرانسه",en:"France"},
  GB:{fa:"انگلیس",en:"UK"}, UK:{fa:"انگلیس",en:"UK"}, US:{fa:"آمریکا",en:"USA"}, CA:{fa:"کانادا",en:"Canada"},
  FI:{fa:"فنلاند",en:"Finland"}, SE:{fa:"سوئد",en:"Sweden"}, NO:{fa:"نروژ",en:"Norway"}, DK:{fa:"دانمارک",en:"Denmark"},
  CH:{fa:"سوئیس",en:"Switzerland"}, AT:{fa:"اتریش",en:"Austria"}, PL:{fa:"لهستان",en:"Poland"}, CZ:{fa:"چک",en:"Czechia"},
  RU:{fa:"روسیه",en:"Russia"}, UA:{fa:"اوکراین",en:"Ukraine"}, TR:{fa:"ترکیه",en:"Turkey"}, IT:{fa:"ایتالیا",en:"Italy"},
  ES:{fa:"اسپانیا",en:"Spain"}, PT:{fa:"پرتغال",en:"Portugal"}, IE:{fa:"ایرلند",en:"Ireland"}, BE:{fa:"بلژیک",en:"Belgium"},
  RO:{fa:"رومانی",en:"Romania"}, BG:{fa:"بلغارستان",en:"Bulgaria"}, HU:{fa:"مجارستان",en:"Hungary"}, GR:{fa:"یونان",en:"Greece"},
  RS:{fa:"صربستان",en:"Serbia"}, HR:{fa:"کرواسی",en:"Croatia"}, SK:{fa:"اسلواکی",en:"Slovakia"}, SI:{fa:"اسلوونی",en:"Slovenia"},
  LT:{fa:"لیتوانی",en:"Lithuania"}, LV:{fa:"لتونی",en:"Latvia"}, EE:{fa:"استونی",en:"Estonia"}, MD:{fa:"مولداوی",en:"Moldova"},
  BR:{fa:"برزیل",en:"Brazil"}, AR:{fa:"آرژانتین",en:"Argentina"}, MX:{fa:"مکزیک",en:"Mexico"}, CL:{fa:"شیلی",en:"Chile"},
  AE:{fa:"امارات",en:"UAE"}, SA:{fa:"عربستان",en:"Saudi"}, QA:{fa:"قطر",en:"Qatar"}, KW:{fa:"کویت",en:"Kuwait"}, OM:{fa:"عمان",en:"Oman"},
  IN:{fa:"هند",en:"India"}, SG:{fa:"سنگاپور",en:"Singapore"}, JP:{fa:"ژاپن",en:"Japan"}, KR:{fa:"کره",en:"Korea"},
  HK:{fa:"هنگ‌کنگ",en:"Hong Kong"}, TW:{fa:"تایوان",en:"Taiwan"}, CN:{fa:"چین",en:"China"}, ID:{fa:"اندونزی",en:"Indonesia"},
  MY:{fa:"مالزی",en:"Malaysia"}, TH:{fa:"تایلند",en:"Thailand"}, VN:{fa:"ویتنام",en:"Vietnam"}, PH:{fa:"فیلیپین",en:"Philippines"},
  AU:{fa:"استرالیا",en:"Australia"}, NZ:{fa:"نیوزیلند",en:"New Zealand"}, ZA:{fa:"آفریقای‌جنوبی",en:"South Africa"},
  SC:{fa:"سیشل",en:"Seychelles"}, CY:{fa:"قبرس",en:"Cyprus"}, LU:{fa:"لوکزامبورگ",en:"Luxembourg"}, IS:{fa:"ایسلند",en:"Iceland"},
  AM:{fa:"ارمنستان",en:"Armenia"}, GE:{fa:"گرجستان",en:"Georgia"}, KZ:{fa:"قزاقستان",en:"Kazakhstan"}, IR:{fa:"ایران",en:"Iran"},
};
// نامِ ISPهای ایران به انگلیسی
const ISP_EN = {
  "رایتل / سامانتل":"Rightel / SamanTel", "همراه اول":"Hamrah-e Aval (MCI)", "ایرانسل":"Irancell",
  "مخابرات":"TCI", "شاتل":"Shatel", "آسیاتک":"AsiaTech", "پارس‌آنلاین":"ParsOnline", "مبین‌نت":"MobinNet",
  "های‌وب":"HiWEB", "صبانت":"Sabanet", "رسپینا":"Respina", "زیتل":"Zitel", "داتک":"Datak", "فن‌آوا":"Fanava",
  "افرانت":"Afranet", "پیشگامان":"Pishgaman", "آروان":"ArvanCloud", "کلادفلر":"Cloudflare", "نامشخص":"Unknown",
};
function localizeCountry(name) {
  const m = String(name).match(/\b([A-Z]{2})\b/);
  if (m && CC_NAMES[m[1]]) { const cc = m[1]; return `${CC_NAMES[cc][LANG] || CC_NAMES[cc].en} ${cc}`; }
  return name;
}
function localizeIsp(isp) { return (LANG === "en" && ISP_EN[isp]) ? ISP_EN[isp] : isp; }

function applyLang() {
  document.documentElement.dir = LANG === "fa" ? "rtl" : "ltr";
  document.documentElement.lang = LANG;
  $$("[data-i18n]").forEach(el => { el.textContent = t(el.getAttribute("data-i18n")); });
  const set = (sel, k) => { const e = $(sel); if (e) e.textContent = t(k); };
  set("#btnTest", "testAll"); set("#btnBest", "best");
  const _cb = $("#btnCfg"); if (_cb) _cb.title = t("cfg_open");
  set("#tab-servers .switch .lbl", "fragment"); set("#routeLbl", "route_lbl2"); set("#modeLbl", "mode_lbl2");
  const rs = $("#routeSel");
  if (rs) {
    const cur = localStorage.getItem("route") || "bypass";
    rs.innerHTML = `<option value="global">${esc(t("route_global"))}</option><option value="bypass">${esc(t("route_bypass"))}</option>`;
    rs.value = cur;
  }
  const ms = $("#modeSel");
  if (ms) {
    ms.innerHTML = `<option value="proxy">${esc(t("mode_proxy"))}</option>`
      + `<option value="tun">${esc(t("mode_tun"))}</option>`
      + `<option value="game">${esc(t("mode_game"))}</option>`;
    ms.value = connMode();
    updateModeHint();
  }
  const vm = $("#vpModeSel");
  if (vm) {
    vm.innerHTML = `<option value="proxy">${esc(t("ae_mode_proxy"))}</option>`
      + `<option value="tun">${esc(t("ae_mode_tun"))}</option>`;
    vm.value = vpMode();
  }
  try { if (typeof renderVpList === "function") renderVpList(); } catch (e) {}
  const s = $("#search"); if (s) s.placeholder = t("search");
  const fw = $("#swFragment"); if (fw) fw.checked = fragNow();
  const mx = $("#swMux"); if (mx) mx.checked = muxNow();
  renderHero();
  updateConnect(); applyNetbar(); renderList();
  if (typeof renderMini === "function") renderMini();
  // عنوانِ پنجره (اسمِ برنامه) هم با زبان عوض شود
  try { if (typeof enhanceAllSelects === "function") enhanceAllSelects(); } catch (e) {}
  try { if (TAURI && window.__TAURI__.window) window.__TAURI__.window.getCurrentWindow().setTitle(t("brand")); } catch (e) {}
}

// آیا داخل Tauri هستیم؟ (وقتی هسته آماده شد invoke را صدا می‌زنیم)
const TAURI = !!(window.__TAURI__);
async function call(cmd, args) {
  if (TAURI) return window.__TAURI__.core.invoke(cmd, args);
  return mock(cmd, args); // در مرورگرِ ساده: دادهٔ نمونه
}

// ---------- دادهٔ نمونه (فقط برای پیش‌نمایشِ ظاهر) ----------
// پرچم از خودِ کدِ کشور ساخته می‌شود (نگاشتِ ثابتِ قبلی خالی بود و هیچ پرچمی
// نمایش داده نمی‌شد). هر کدِ دو-حرفیِ A-Z خودبه‌خود یک پرچمِ ایموجی دارد.
const FLAG_OK = /^[A-Z]{2}$/;
const flagOf = (cc) => FLAG_OK.test(String(cc || ""))
  ? String.fromCodePoint(...[...cc].map(c => c.codePointAt(0) + 0x1F1E6 - 65)) : "";
let MOCK = [
  { link:"__relay__", cc:"", name:"رله (بلک‌اوت)", icon:"", ping:null },
  { link:"a", cc:"DE", name:"DE | Frankfurt", ping:118 },
  { link:"b", cc:"NL", name:"NL | Amsterdam", ping:142 },
  { link:"c", cc:"FI", name:"FI | Helsinki", ping:156 },
  { link:"d", cc:"FR", name:"FR | Paris", ping:171 },
  { link:"e", cc:"CH", name:"CH | Zurich", ping:188 },
  { link:"f", cc:"GB", name:"GB | London", ping:203 },
  { link:"g", cc:"SE", name:"SE | Stockholm", ping:224 },
  { link:"h", cc:"US", name:"US | New York", ping:262 },
  { link:"i", cc:"CA", name:"CA | Toronto", ping:288 },
  { link:"j", cc:"TR", name:"TR | Istanbul", ping:null },
];
function mock(cmd, args) {
  if (cmd === "list_servers") return Promise.resolve(MOCK);
  if (cmd === "test_all") return new Promise(r => setTimeout(() =>
    r((args?.links || []).map(() => 90 + Math.floor(Math.random()*400))), 700));
  if (cmd === "detect_net") return Promise.resolve({ isp:"سامانتل (نمونه)", ip:"5.1.2.3", cc:"IR", country:"Iran" });
  if (cmd === "exit_info") return Promise.resolve({ isp:"OVH", ip:"216.106.189.166", cc:"FR", country:"France · Paris" });
  if (cmd === "get_log") return Promise.resolve(["12:00:00  نمونه‌ی لاگ", "12:00:03 متصل شد"]);
  return Promise.resolve(null);
}

// ---------- وضعیت ----------
// open = کشورهایی که ردیفشان باز است (مثلِ ویندسکرایب — همهٔ سرورهای آن کشور دیده می‌شود)
const S = { sel:null, onId:null, connected:false, busy:false, rows:[], filter:"", isp:"", detectedIsp:"", ip:"", selCc:"", selBestPing:null, exitInfo:null, testLinks:null, connectedAt:null, testing:false, installingCores:false, usage:null, act:null, rate:null, prevU:null, livePing:null, open:new Set(), page:new Map(),
  vpLocs:null, vpPing:{}, vpPinging:false, vpAutoPing:null, vpSel: localStorage.getItem("vp_region") || "", vpOnRegion:null, vpOnMode:null };

// مدتِ اتصال + نشانگرِ Kill Switch (پایینِ صفحه)
function fmtDur(ms) {
  const s = Math.floor(ms / 1000), h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), sec = s % 60;
  return (h ? String(h).padStart(2, "0") + ":" : "") + String(m).padStart(2, "0") + ":" + String(sec).padStart(2, "0");
}
// مصرفِ داده‌ی واقعی (از آمارِ xray) — هر ۳ ثانیه، فقط وقتی وصلیم
function fmtBytes(n) {
  n = Number(n) || 0;
  if (n < 1024) return n + "B";
  if (n < 1048576) return (n / 1024).toFixed(0) + "KB";
  if (n < 1073741824) return (n / 1048576).toFixed(1) + "MB";
  return (n / 1073741824).toFixed(2) + "GB";
}
// ══════════════════════════════════════════════════════════════════════════
//  زمان‌بندِ کم‌مصرف — وقتی پنجره مخفی/مینیمایز است هیچ کاری نمی‌کند.
//  قبلاً هر ۳ ثانیه یک درخواستِ *واقعیِ اینترنتی* برای پینگ می‌رفت (حتی وقتی
//  اپ در سینی بود). حالا هر کار دوره‌ی خودش را دارد و همه با مخفی‌شدنِ پنجره
//  متوقف می‌شوند → مصرفِ CPU/GPU/دیتا نزدیکِ صفر در حالتِ بی‌کار.
// ══════════════════════════════════════════════════════════════════════════
const AWAKE = () => document.visibilityState === "visible";
const TICK = { usage: 0, act: 0, ping: 0, alive: 0 };
const EVERY = { usage: 8000, act: 10000, ping: 30000, alive: 10000 };

async function pollTick() {
  if (!TAURI || !AWAKE()) return;
  const now = Date.now();

  // وضعیتِ اتصال (ارزان، محلی)
  // failover: موتور خودش سرور را عوض کرده؟ (یک‌بار خبر بده و وضعیت را هم‌قدم کن)
  if (now - (TICK.fb || 0) > 8000) {
    TICK.fb = now;
    try {
      const fb = await call("take_failover");
      if (fb) {
        S.connected = true; S.exitInfo = null; S.connectedAt = S.connectedAt || Date.now();
        status(t("fb_switch").replace("{n}", fb[0] || ""));
        updateConnect(); renderHero();
      }
    } catch (e) {}
  }
  if (now - TICK.alive >= EVERY.alive && !S.busy) {
    TICK.alive = now;
    try {
      const on = await call("is_connected");
      if (on !== S.connected) {
        S.connected = on;
        S.onId = on ? S.sel : null;
        if (!on) { S.connectedAt = null; S.exitInfo = null; S.usage = null; S.rate = null; status(t("conn_lost")); }
        updateConnect(); renderHero();
      }
    } catch (e) {}
  }
  if (!S.connected) { S.usage = null; S.act = null; S.rate = null; S.prevU = null; S.livePing = null; paintTiles(); return; }

  // مصرفِ داده (محلی — بدونِ ترافیکِ اینترنت)
  if (now - TICK.usage >= EVERY.usage) {
    TICK.usage = now;
    try {
      const u = await call("usage");
      if (S.prevU && now > S.prevU.t) {
        const dt = (now - S.prevU.t) / 1000;
        S.rate = [Math.max(0, u[0] - S.prevU.u[0]) * 8 / dt / 1e6,
                  Math.max(0, u[1] - S.prevU.u[1]) * 8 / dt / 1e6];
      }
      S.prevU = { u, t: now }; S.usage = u;
    } catch (e) {}
  }

  // فعالیتِ اینترنت (خواندنِ فایلِ محلی) — فقط وقتی تبِ سرورها بازست
  if (now - TICK.act >= EVERY.act && document.querySelector("#tab-servers.active")) {
    TICK.act = now;
    try { S.act = await call("activity", { limit: 14 }); } catch (e) {}
  }

  // پینگِ زنده — تنها کاری که واقعاً اینترنت مصرف می‌کند: هر ۲۰ ثانیه، نه ۳
  if (now - TICK.ping >= EVERY.ping) {
    TICK.ping = now;
    try { const lp = await call("live_ping"); if (lp >= 0) { S.livePing = lp; pushPingHist(lp); } } catch (e) {}
  }
  paintTiles();
}
setInterval(pollTick, 4000);
// با برگشتنِ پنجره فوراً یک‌بار تازه کن (تا کاربر داده‌ی کهنه نبیند)
let _trimT = null;
document.addEventListener("visibilitychange", () => {
  document.documentElement.classList.toggle("bg-idle", !AWAKE());
  if (AWAKE()) {
    if (_trimT) { clearTimeout(_trimT); _trimT = null; }
    TICK.usage = TICK.act = TICK.ping = TICK.alive = 0; pollTick();
  } else if (TAURI) {
    flushPingCache();   // قبل از مخفی‌شدن، کشِ پینگ را حتماً ذخیره کن
    // ۵ ثانیه بعد از مخفی‌شدن حافظه را پس بده (اگر سریع برگشت، لغو می‌شود)
    _trimT = setTimeout(() => { call("trim_memory").catch(() => {}); _trimT = null; }, 5000);
  }
});

// کاشیِ «تأخیر» (پینگ + مصرفِ داده) و کاشیِ «فعالیتِ اینترنت»
function paintTiles() {
  // --- تأخیر ---
  const big = $("#latMs"), sub = $("#latSub"), wrap = big && big.parentElement;
  if (big && wrap) {
    let ms = null;
    if (S.connected && S.livePing != null && S.livePing >= 0) ms = S.livePing;   // زنده
    else if (S.connected && S.selBestPing != null && S.selBestPing >= 0) ms = S.selBestPing;
    else if (S.sel) { const r = S.rows.find(x => x.link === S.sel); if (r && r.ping >= 0) ms = r.ping; }
    wrap.classList.remove("y", "r", "n");
    if (ms == null) { big.textContent = "—"; wrap.classList.add("n"); }
    else {
      big.textContent = ms;
      const tcls = pingClass(ms);
      if (tcls === "bad") wrap.classList.add("r"); else if (tcls === "mid") wrap.classList.add("y");
    }
    if (sub) {
      sub.textContent = S.connected
        ? (S.exitInfo && S.exitInfo.country ? t("exit_from") + " " + S.exitInfo.country : t("checking_exit"))
        : (S.sel ? t("press_test") : t("heroSub0"));
    }
  }
  // --- مصرفِ داده (کنارِ پینگ، نه پایینِ صفحه) ---
  const u = S.usage || [0, 0];
  const up = $("#upVal"), dn = $("#downVal");
  if (up) up.textContent = fmtBytes(u[0]);
  if (dn) dn.textContent = fmtBytes(u[1]);
  // --- پهنای باند: مصرفِ لحظه‌ای در برابرِ ظرفیتِ اندازه‌گیری‌شده ---
  const capD = Number(localStorage.getItem("bw_cap_dn") || 0);
  const capU = Number(localStorage.getItem("bw_cap_up") || 0);
  const r = S.rate || [0, 0];
  const setBar = (barId, valId, capId, mbps, cap) => {
    const b = $(barId), v = $(valId), cEl = $(capId);
    if (v) v.textContent = mbps >= 10 ? mbps.toFixed(0) : mbps.toFixed(1);
    if (cEl) cEl.textContent = cap > 0 ? " / " + (cap >= 10 ? cap.toFixed(0) : cap.toFixed(1)) : "";
    if (b) {
      const max = cap > 0 ? cap : Math.max(1, mbps * 1.4);
      const pct = Math.min(100, (mbps / max) * 100);
      b.style.width = pct.toFixed(1) + "%";
      b.style.background = pct > 85 ? "var(--red)" : pct > 60 ? "var(--amber)" : "var(--grn)";
    }
  };
  setBar("#bwDn", "#bwDnV", "#bwDnC", r[1] || 0, capD);
  setBar("#bwUp", "#bwUpV", "#bwUpC", r[0] || 0, capU);
  const capEl = $("#bwCap");
  if (capEl) capEl.textContent = (capD > 0 || capU > 0)
    ? t("bw_cap").replace("{d}", capD).replace("{u}", capU) : t("bw_cap_none");

  // --- فعالیتِ اینترنت ---
  const al = $("#actList");
  if (al) {
    const rows = S.act || [];
    al.innerHTML = rows.length
      ? rows.map(a => `<div class="act"><span class="act-dot"></span>
          <span class="act-host">${esc(a.host)}</span>
          <span class="act-n">${a.hits > 1 ? "\u00d7" + a.hits : ""}</span></div>`).join("")
      : `<div class="act-empty">${esc(S.connected ? t("act_empty") : t("act_off"))}</div>`;
  }
}

setInterval(() => {
  if (!AWAKE()) return;                    // پنجره مخفی است — کاری نکن
  const el = document.querySelector("#connStats"); if (!el) return;
  if (S.connected && S.connectedAt) {
    // صادقانه: Kill Switch (اتصالِ مجددِ خودکار) فقط در حالتِ پراکسی است؛ در TUN/گیم
    // اگر تونل بیفتد نمی‌شود بی‌UAC برش گرداند، پس اپ قطع را اعلام می‌کند.
    const m = connMode();
    const guard = m === "proxy" ? (LANG === "fa" ? "Kill Switch روشن" : "Kill Switch on")
                : m === "game"  ? (LANG === "fa" ? "گیم — کلِ سیستم" : "Game — whole system")
                                : (LANG === "fa" ? "TUN — کلِ سیستم" : "TUN — whole system");
    // مصرفِ داده به کاشیِ «تأخیر» منتقل شد؛ پایینِ صفحه فقط زمان و وضعیت
    el.textContent = fmtDur(Date.now() - S.connectedAt) + "  \u00b7  " + guard;
  } else el.textContent = "";
}, 1000);

// رندرِ زنده با debounce (موقعِ تستِ زنده، صدها به‌روزرسانی را جمع می‌کند)
let _renderTimer = null;
function scheduleRender() { if (_renderTimer) return; _renderTimer = setTimeout(() => { _renderTimer = null; renderList(); }, 350); }

// هدر (اسمِ کشور + خروج از) — با تغییرِ زبان هم درست به‌روز می‌شود
function renderHero() {
  try { paintTiles(); } catch (e) {}
  // در حالِ اتصال: به‌جای متنِ عادی، راهنمای کنسل را نشان بده
  if (S.busy) { $("#heroName").textContent = t("connecting"); $("#heroSub").textContent = t("cancel_hint"); return; }
  if (!S.sel) { $("#heroName").textContent = t("heroName0"); $("#heroSub").textContent = t("heroSub0"); return; }
  // وقتی متصلیم و محلِ واقعیِ خروج را داریم، همان کشورِ واقعی را نشان بده (دقیق‌تر از برچسبِ کانفیگ)
  const cc = (S.connected && S.exitInfo && S.exitInfo.cc) ? S.exitInfo.cc : S.selCc;
  $("#heroName").textContent = cc ? ccName(cc) : "—";
  if (S.connected && S.exitInfo && S.exitInfo.country) {
    const inIran = String(S.exitInfo.cc || "").toUpperCase() === "IR";
    $("#heroSub").textContent = (inIran ? t("exit_iran_warn") + " " : t("exit_from") + " ")
      + S.exitInfo.country + (S.exitInfo.ip ? " (" + S.exitInfo.ip + ")" : "");
    $("#heroSub").classList.toggle("warn", inIran);
  }
  else if (S.connected) $("#heroSub").textContent = t("checking_exit");
  else $("#heroSub").textContent = (S.selBestPing != null && S.selBestPing >= 0)
    ? ((LANG === 'fa' ? 'بهترین پینگِ این کشور: ' : 'Best ping: ') + S.selBestPing + 'ms') : t("heroSub0");
}

// ---------- یادگیریِ کانفیگ‌های کارآمد برای هر ISP ----------
function ispKey() { return "ok_" + (S.isp || "?"); }
function rememberWorking(links) { try { localStorage.setItem(ispKey(), JSON.stringify(links)); } catch (e) {} }
function rememberedSet() { try { return new Set(JSON.parse(localStorage.getItem(ispKey()) || "[]")); } catch (e) { return new Set(); } }

// ══════════════════════════════════════════════════════════════════════════
//  کشِ نتیجهٔ تست — «کانفیگ‌های مرده را فراموش کن، زنده‌ها را اول بیاور»
//  کانفیگ‌ها از تلگرام/گیت‌هاب می‌آیند و بیشترشان بعد چند روز می‌میرند. هر بار
//  تستِ کامل از صفر = هدر دادنِ دیتا روی جسدها. اینجا نتیجهٔ هر لینک با زمان
//  ذخیره می‌شود: مردهٔ قدیمی (>۲ روز) از لیست حذف می‌شود، زندهٔ قدیمی اول لیست
//  می‌آید و پینگِ کهنه‌اش نشان داده می‌شود تا کاربر بداند تقریبی است.
// ══════════════════════════════════════════════════════════════════════════
// نسخهٔ ۲: پینگ‌های روشِ قبلی (keep-alive روی یک تونل، بدونِ هزینهٔ اتصالِ تازه)
// خوش‌بینانه و «دروغ» بودند؛ کشِ قدیمی دور ریخته می‌شود تا عددِ کهنه نمایش داده نشود.
// نسخهٔ ۳: کشِ نسخهٔ ۲ به‌خاطرِ تلاقیِ تستِ پس‌زمینه با «تست همه» آلوده شد (کلِ دسته
// به اشتباه «مرده» ثبت می‌شد و سرورهای سالم از لیست می‌افتادند) → دور ریخته می‌شود.
// نسخهٔ ۴: روشِ اندازه‌گیریِ پینگ عوض شد (Agentِ مشترک + HTTP به‌جای اتصالِ تازهٔ
// HTTPS)؛ اعدادِ قبلی ~۴ برابرِ RTTِ واقعی بودند → کشِ کهنه دور ریخته می‌شود تا
// لیست با معیارِ درست از نو پر شود.
const PING_CACHE_KEY = "ping_cache4";
try {
  ["ping_cache", "ping_cache2", "ping_cache3", "fresh20"].forEach(k => localStorage.removeItem(k));
} catch (e) {}
const DEAD_FORGET_MS = 2 * 24 * 3600 * 1000;   // مردهٔ ۲ روزه → حذف
const DEAD_RETRY_MS = 30 * 60 * 1000;          // سرورِ تازه مرده: تا ۳۰ دقیقه دوباره تست نشود
function loadPingCache() {
  try {
    const c = JSON.parse(localStorage.getItem(PING_CACHE_KEY) || "{}");
    // پاکسازی دوره‌ای خودِ کش (جلوی رشدِ بی‌نهایت)
    const now = Date.now();
    for (const k of Object.keys(c)) if (now - c[k].t > 14 * 24 * 3600 * 1000) delete c[k];
    return c;
  } catch (e) { return {}; }
}
// ذخیرهٔ debounced: تستِ دسته‌ای savePingCache را چندبار پشتِ هم صدا می‌زند؛
// هر فراخوانیِ جدید، تایمرِ قبلی را لغو می‌کند تا فقط آخرین حالت ذخیره شود.
let _pingSaveTimer = null, _pingSavePending = null;
function savePingCache(c) {
  _pingSavePending = c;
  if (_pingSaveTimer) clearTimeout(_pingSaveTimer);
  _pingSaveTimer = setTimeout(() => {
    _pingSaveTimer = null;
    const data = _pingSavePending; _pingSavePending = null;
    try { if (data) localStorage.setItem(PING_CACHE_KEY, JSON.stringify(data)); } catch (e) {}
  }, 400);
}
function flushPingCache() {
  if (_pingSaveTimer) { clearTimeout(_pingSaveTimer); _pingSaveTimer = null; }
  const data = _pingSavePending; _pingSavePending = null;
  try { if (data) localStorage.setItem(PING_CACHE_KEY, JSON.stringify(data)); } catch (e) {}
}
// بعد از هر تستِ کامل صدا زده می‌شود — فقط لینک‌هایی که الان واقعاً تست شدند
function updatePingCache(links, pings, jitters) {
  const c = loadPingCache(); const now = Date.now();
  links.forEach((l, i) => {
    const p = pings[i] ?? -1;
    if (p === -2) return;                  // تست‌نشده در کش ننشیند (وگرنه «مرده» حساب می‌شود)
    const j = (jitters && jitters[i]) || 0;
    // ⚠️ زنده و مرده هر دو ثبت شوند. قبلاً «مردهٔ جدید» حذف می‌شد و freshFill
    // (هر ۱۲ ثانیه) همان سرورهای تست‌شدهٔ مرده را از نو با دانلود تست می‌کرد →
    // حلقهٔ بی‌پایانِ وصل/قطع و خوردنِ پهنای‌باند. DEAD_RETRY_MS بعداً تستِ دوباره را
    // ممکن می‌کند و DEAD_FORGET_MS مردهٔ کهنه را کامل حذف می‌کند.
    c[l] = { p, j, t: now };
  });
  savePingCache(c);
}
// اعمالِ کش روی ردیف‌ها: مردهٔ کهنه حذف، زندهٔ کهنه اول + پینگِ کهنه با نشانگر
async function applyPingCache(rows) {
  const c = loadPingCache();
  const now = Date.now();
  let dropped = 0;
  let out = rows.filter(r => {
    if (r.link === "__relay__") return true;
    const e = c[r.link];
    if (!e) return true;                          // بیسابقه → بماند
    if (e.p < 0 && now - e.t > DEAD_FORGET_MS) { dropped++; return false; }   // مردهٔ کهنه → حذف
    return true;
  });
  out.forEach(r => {
    const e = c[r.link];
    if (e && e.p >= 0 && r.ping == null) {
      r.ping = e.p;
      r.jitter = e.j || 0;
      // فقط نتایجِ قدیمی‌تر از ۶ ساعت «تقریبی» علامت می‌خورند؛ تستِ هوشمند به
      // نتایجِ تازه اعتماد می‌کند و دوباره تستشان نمی‌کند.
      r.stale = (now - e.t) > 12 * 3600 * 1000;
    }
  });
  // زنده‌ها (تازه یا کهنه) بالای لیست گروه‌بندی می‌شوند چون groupedRows بر اساس bestPing سورت می‌کند
  if (dropped > 0) logUi(LANG==='fa'?`از کش: ${dropped} کانفیگِ مردهٔ کهنه حذف شد`:`cache: ${dropped} long-dead configs dropped`);
  savePingCache(c);
}

// ---------- «۲۰ تازه»: مستقل از تستِ ۹۰تایی ----------
// در پس‌زمینه هر بار ۲۰ کانفیگِ *هرگزتست‌نشده* برداشته می‌شود، تأخیرِ واقعی می‌گیرد و
// زنده‌ها نگه داشته می‌شوند؛ نتیجه: همیشه ۲۰ کانفیگِ تازهٔ دارای پینگ بالای لیست.
// قفلِ مشترکِ هستهٔ تست: «تست همه» و تستِ پس‌زمینهٔ «۲۰ تازه» نباید هم‌زمان اجرا شوند
// (قبلاً هر بار تلاقی می‌کردند، هسته به هر دو دسته -1 می‌داد و آن ۹۰ کانفیگ
// به اشتباه «مرده» در کش ثبت می‌شدند → بعدش هیچ سروری برای وصل‌شدن نمی‌ماند).
let TEST_LOCK = Promise.resolve();
function withTestLock(fn) {
  const run = TEST_LOCK.then(fn, fn);
  TEST_LOCK = run.then(() => {}, () => {});
  return run;
}

const FRESH_KEY = "fresh20";
const FRESH_TARGET = 20;
const FRESH_AGE = 12 * 3600 * 1000;
let FRESH_BUSY = false, FRESH_LAST = 0;

function freshGet() {
  try {
    const now = Date.now();
    const a = JSON.parse(localStorage.getItem(FRESH_KEY) || "[]");
    return (Array.isArray(a) ? a : []).filter(x => x && x.link && now - (x.at || 0) < FRESH_AGE);
  } catch (e) { return []; }
}
function freshSet(list) {
  try { localStorage.setItem(FRESH_KEY, JSON.stringify(list.slice(0, 40))); } catch (e) {}
}

async function freshFill() {
  // ⚠️ هنگامِ اتصال هم لیستِ «تازه‌ها» نباید خشک بماند، ولی دانلودِ ۲۶۲KB×۳۰ هم
  // نباید پهنای‌باندِ تونلِ فعال را بخورد (همان چیزی که سرعتِ شابگرد را از v2ray
  // کمتر نشان می‌داد). پس:
  //   • حالتِ پراکسی + وصل → فقط «پینگ» (چند ۲۰۴ِ کوچک)، بدونِ دانلودِ سرعت.
  //   • TUN/گیم → هیچ تستی؛ چون ترافیکِ خودِ تست هم از تونل می‌گذرد و عدد بی‌معنی است.
  if (FRESH_BUSY || S.testing || S.busy || !S.rows.length) return;
  if (S.connected && connMode() !== "proxy") return;
  // همیشه «سبک»: فقط پینگ، بدونِ هیچ دانلودی. قبلاً تا قبل از اتصال، ۳۰ کانفیگ
  // با دانلودِ کاملِ سرعت تست می‌شدند (~۳۰MB در هر بار) و روی سیم‌کارت حساب داشت.
  const thin = !!S.connected;
  // تا وقتی به ۲۰ نرسیدیم سریع‌تر پر می‌کنیم؛ بعد از آن فقط گاهی (برای تازه‌سازی)
  // وقتی وصلیم، پینگ‌ها از تونل می‌روند → فاصلهٔ بیشتر تا مصرفِ دادهٔ پس‌زمینه کم شود
  const gap = thin ? 60000 : (freshGet().length < FRESH_TARGET ? 6000 : 30000);
  if (Date.now() - FRESH_LAST < gap) return;
  const fresh = freshGet();
  const have = new Set(fresh.map(f => f.link));
  if (have.size >= FRESH_TARGET) return;
  const cache = loadPingCache();
  // فقط کانفیگ‌هایی که هرگز تست نشده‌اند → واقعاً «تازه»
  const nowC = Date.now();
  let cands = S.rows.filter(r => {
    if (r.link === "__relay__" || have.has(r.link)) return false;
    const e = cache[r.link];
    // زندهٔ کش‌شده لازم نیست؛ مردهٔ تازه هم ۳۰ دقیقه صبر می‌کند (جلوگیری از حلقهٔ تست)
    if (e && (e.p >= 0 || nowC - e.t < DEAD_RETRY_MS)) return false;
    return true;
  });
  if (!cands.length) return;
  const ranked = await rankForMyNet(cands);
  if (ranked) cands = ranked;
  const need = FRESH_TARGET - have.size;
  // هنگامِ اتصال دستهٔ کوچک‌تر: CPU/پورتِ کمتر و بارِ کمتر روی تونل
  const batch = cands.slice(0, Math.min(need + 5, thin ? 5 : 30)).map(r => r.link);
  if (!batch.length) return;
  FRESH_BUSY = true; FRESH_LAST = Date.now();
  try {
    const t0 = Date.now();
    // با قفلِ مشترک: اگر «تست همه»ی کاربر در جریان است، اصلاً شروع نکن
    const pings = await withTestLock(async () => {
      if (S.testing) return null;
      return await call("test_all", { links: batch, pingOnly: true });
    });
    if (!pings) { FRESH_BUSY = false; return; }
    // اگر تستِ دیگری در جریان بود، هسته فوراً همه را -1 می‌دهد → کش را خراب نکن
    const pv = pings.map(testPing);
    if (pv.every(p => p < 0) && Date.now() - t0 < 1500) { FRESH_BUSY = false; return; }
    updatePingCache(batch, pv);
    rememberWorking(batch.filter((_, i) => pv[i] >= 0));
    const now = Date.now();
    const found = batch.map((l, i) => ({ link: l, ping: pv[i], at: now })).filter(x => x.ping >= 0);
    freshSet(fresh.concat(found));
    // یک Map به‌جای find خطی برای هر لینک (۹٬۸۶۲ ردیف × ۳۰ لینک در هر دور)
    const byKey = new Map(S.rows.map(x => [x.link, x]));
    // سرعتِ اندازه‌گیری‌نشده (۰) مقدارِ قبلی را پاک نکند
    batch.forEach((l, i) => { const r = byKey.get(l); if (r) { r.ping = pv[i]; const kb = testKbps(pings[i]); if (kb > 0) r.kbps = kb; } });
    scheduleRender();                              // رندرِ کاملِ هم‌زمان لازم نیست
  } catch (e) {}
  FRESH_BUSY = false;
}
// فاصلهٔ تیک ۱۲ ثانیه؛ خودِ freshFill فاصلهٔ ۲۵ ثانیه‌ای بینِ دورها را رعایت می‌کند
setInterval(() => { if (AWAKE()) freshFill(); }, 20000);

// ---------- «کانفیگِ روز» — بهترین ۵ برای اشتراک با دوستان ----------
const DAILY_KEY = "daily5";
function updateDaily5(cfgs) {
  const ok = cfgs.filter(r => r.ping != null && r.ping >= 0)
                 .sort((a, b) => a.ping - b.ping).slice(0, 5)
                 .map(r => ({ link: r.link.split("#")[0], ping: r.ping }));
  if (ok.length >= 3) { try { localStorage.setItem(DAILY_KEY, JSON.stringify({ at: Date.now(), list: ok })); } catch (e) {} }
  renderDailyBtn();
}
function dailyText() {
  try {
    const d = JSON.parse(localStorage.getItem(DAILY_KEY) || "null");
    if (!d || !d.list.length) return "";
    const when = new Date(d.at).toLocaleDateString(LANG==='fa'?'fa-IR':'en-US');
    const head = LANG==='fa' ? `🌙 شبگرد — ${when} — ${d.list.length} سرورِ برتر:\n`
                             : `Shabgard — ${when} — top ${d.list.length} servers:\n`;
    return head + d.list.map((s,i)=>`${i+1}. ${s.link}`).join("\n");
  } catch (e) { return ""; }
}

const ISP_LIST = ["رایتل / سامانتل","همراه اول","ایرانسل","مخابرات","شاتل","آسیاتک",
  "پارس‌آنلاین","مبین‌نت","های‌وب","صبانت","رسپینا","زیتل","داتک","فن‌آوا","افرانت","پیشگامان","سایر"];

function applyNetbar() {
  const overridden = !!localStorage.getItem("isp_override");
  const label = LANG === "fa" ? "نتِ تو" : "Your net";
  const editT = overridden ? (LANG === "fa" ? "دستی" : "manual") : (LANG === "fa" ? "تغییر" : "change");
  const unknown = LANG === "fa" ? "نامشخص" : "Unknown";
  $("#netbar").innerHTML = `${label}: <b>${esc(localizeIsp(S.isp) || unknown)}</b>` +
    (S.ip ? ` <span class="dim">(${esc(S.ip)})</span>` : "") +
    ` <span class="edit-isp">${editT}</span>`;
}

async function detectNet() {
  const override = localStorage.getItem("isp_override");
  if (override) S.isp = override;
  try {
    const net = await call("detect_net");
    S.detectedIsp = net.isp || "نامشخص";
    S.ip = net.ip || "";
    if (!override) S.isp = S.detectedIsp;
  } catch (e) { if (!override) S.isp = "نامشخص"; }
  applyNetbar();
  renderList(); // تا ⭐های نتِ تو نمایش داده شوند
}

function openIspPicker() {
  const grid = $("#ispGrid"); grid.innerHTML = "";
  const cur = localStorage.getItem("isp_override");
  const opts = ["خودکار (" + (S.detectedIsp || "?") + ")", ...ISP_LIST];
  opts.forEach((name, i) => {
    const b = document.createElement("button");
    b.className = "isp-opt" + (((i === 0) && !cur) || name === cur ? " on" : "");
    b.textContent = name;
    b.onclick = () => {
      if (i === 0) { localStorage.removeItem("isp_override"); S.isp = S.detectedIsp || "نامشخص"; }
      else { localStorage.setItem("isp_override", name); S.isp = name; }
      applyNetbar(); renderList();
      $("#ispModal").classList.remove("open");
      status(t("your_net") + " " + S.isp);
    };
    grid.appendChild(b);
  });
  $("#ispModal").classList.add("open");
}
$("#netbar").onclick = openIspPicker;
$("#ispClose").onclick = () => $("#ispModal").classList.remove("open");
$("#ispModal").onclick = (e) => { if (e.target.id === "ispModal") $("#ispModal").classList.remove("open"); };

// ---------- مودال‌ها ----------
// کانفیگ/برنامه‌ها مودال‌اند؛ رله یک تبِ جداست. هر مودال با دکمهٔ ×، کلیک روی
// پس‌زمینه یا Esc بسته می‌شود.
const openM = (id) => { const el = $(id); if (el) el.classList.add("open"); };
const closeM = (id) => { const el = $(id); if (el) el.classList.remove("open"); };
function bindModal(id, closeId, onOpen) {
  const el = $(id), c = $(closeId);
  if (c) c.onclick = () => closeM("#" + id);
  if (el) {
    el.onclick = (e) => { if (e.target === el) closeM("#" + id); };
    if (onOpen) el._onOpen = onOpen;
  }
}
// از داخلِ تنظیمات باز می‌شود → تنظیمات بسته شود تا دو لایه روی هم نیفتند
function showM(id) {
  closeM("#setModal");
  openM("#" + id);
  const r = $(id); if (r && r._onOpen) r._onOpen();
  paintRelay();
  try { paintAether(); } catch (e) {}
}
bindModal("cfgModal", "#cfgClose");
bindModal("paModal", "#paClose", () => { if (!paLoaded) paLoad(false); try { paPaintModeNote(); } catch (e) {} });
const _on = (sel, fn) => { const b = $(sel); if (b) b.onclick = fn; };
_on("#btnCfg", () => showM("cfgModal"));
_on("#btnApps", () => showM("paModal"));
_on("#btnCfgOpen", () => showM("cfgModal"));
_on("#btnPaOpen", () => showM("paModal"));

// ---------- تب‌های اصلی: سرورها ↔ رله ----------
function switchTab(name) {
  $$("#mainTabs .tab-btn").forEach(b => b.classList.toggle("on", b.dataset.tab === name));
  $$(".panel").forEach(p => {
    if (p.id === "tab-servers" || p.id === "tab-relay" || p.id === "tab-aether") p.classList.toggle("active", p.id === "tab-" + name);
  });
  // پنلِ تازه از بالا شروع شود (وگرنه اگر روی تبِ قبلی اسکرول کرده بودی، وسطِ صفحه فرود می‌آمدی)
  const pane = $("#tab-" + name); if (pane) pane.scrollTop = 0;
  if (name === "relay") { try { regenRelay(); } catch (e) {} try { paintRelay(); } catch (e) {} }
  if (name === "aether") { try { paintAether(); } catch (e) {} try { if (S.vpLocs === null) vpLoadLocs(false); else renderVpList(); } catch (e) {} }
  if (name === "servers") { try { renderList(); } catch (e) { console.error(e); } }
}
$$("#mainTabs .tab-btn").forEach(b => b.onclick = () => switchTab(b.dataset.tab));
_on("#logCopy", async () => {
  const txt = ($("#logPre") && $("#logPre").textContent) || "";
  await copyText(txt);
  status(t("copied"));
});
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  ["#setModal", "#cfgModal", "#paModal", "#logModal", "#anModal", "#qrModal", "#ispModal"]
    .forEach(id => closeM(id));
});

// ---------- لیستِ سرورها ----------
// بهترین پینگِ زنده‌ی کل لیست — مبنای رنگِ نسبی
// بهترین پینگِ زنده — یک‌بار در هر render حساب می‌شود. قبلاً برای «هر» ردیف کلِ
// لیست (حالا ~۱۳هزار کانفیگ) دوباره گشته می‌شد و با لیستِ بزرگ CPU می‌خورد.
let BEST_PING = null;
function computeBestPing() {
  let best = null;
  for (const r of S.rows) {
    if (r.ping != null && r.ping >= 0 && (best == null || r.ping < best)) best = r.ping;
  }
  return best;
}
function bestWorkingPing() { return BEST_PING ?? computeBestPing(); }
// سبز = جزو بهترین‌ها، نه آستانه‌ی ثابتِ اروپا: عددِ تستِ ما شاملِ handshake کاملِ
// TLS است و از ایران همیشه چندصد ms می‌شود؛ با آستانه‌ی ثابتِ ۲۰۰ هیچ‌وقت سبز نبود.
function pingClass(p){
  if (p == null) return "";
  if (p === -2) return "unk";            // تست‌نشده (سقفِ ۱۰ سرورِ خوب) — نه خراب
  if (p < 0) return "bad";
  const best = bestWorkingPing();
  if (p <= Math.max(600, (best ?? 400) * 1.6)) return "good";
  if (p <= Math.max(1500, (best ?? 900) * 3)) return "mid";
  return "bad";
}
function pingText(p){ if(p==null) return ""; if(p===-2) return "—"; if(p<0) return ""; return p+"ms"; }
// خروجیِ تست حالا [پینگ، سرعت(KB/s)] است — با عددِ سادهٔ نسخهٔ قبل هم سازگار می‌ماند
function testPing(p){ return Array.isArray(p) ? (p[0] ?? -1) : (p ?? -1); }
function testKbps(p){ return Array.isArray(p) ? (p[1] ?? 0) : 0; }
// خروجیِ تست حالا [پینگ، سرعت، جیتر] است
function testJitter(p){ return Array.isArray(p) ? (p[2] ?? 0) : 0; }
const SLOW_KBPS = 20;   // کمتر از این = «پینگِ خوب ولی سرعتِ نزدیکِ صفر»
// رتبه‌بندی: امتیاز = پینگ + جریمهٔ ناپایداری (جیتر × ۲) + جریمهٔ بی‌سرعتی.
// قبلاً فقط پینگ بود و سرورِ لرزان (۱۲۰ms یک‌بار، ۶۰۰ms بارِ بعد) بالای لیست
// می‌نشست؛ برای تماس/بازی این بدترین انتخاب است.
// رتبه‌بندی: پینگ + جیتر، منهای سرعت. قبلاً سرعتِ بالای ۲۰K هیچ امتیازی نداشت و
// سرورِ ۲۵K/۸۰ms بالای سرورِ ۶۷۰K می‌نشست — «بهترین» عملاً کندترین بود.
// هر ۴K ≈ یک نمرهٔ پینگ، سقفِ اثر ۴۰۰ نمره (≈۱٫۶MB/s).
function pingOrder(r){
  if (r.ping == null || r.ping === -2) return 1e6;   // تست‌نشده = ناشناخته، نه مرده
  if (r.ping < 0) return 1e9;
  const kbps = r.kbps || 0;
  if (kbps > 0 && kbps < SLOW_KBPS) return 1e5 + r.ping;   // زنده ولی بی‌مصرف: تهٔ سالم‌ها
  return r.ping + Math.max(0, r.jitter || 0) * 2 - Math.min(400, kbps / 4);
}
function kbpsText(r){ return (r.kbps && r.kbps > 0) ? Math.round(r.kbps) + "K" : ""; }
// نامِ کوتاهِ سرور برای ردیفِ بسته — پرچمِ ایموجی و «@کانال» حذف می‌شوند
function shortName(name){
  return String(name || "").replace(/[\u{1F1E6}-\u{1F1FF}][\u{1F1E6}-\u{1F1FF}]/gu, "")
    .replace(/@[\w._-]+/g, "").replace(/\s+/g, " ").trim();
}
// پینگِ کهنه (از کشِ دفعهٔ قبل) با «≈» مشخص می‌شود تا کاربر بداند تقریبی است
function stalePingText(r){ const base = pingText(r.ping); return (r.stale && r.ping >= 0) ? "≈" + base : base; }

const ccName = (cc) => {
  if (!cc || cc === "??") return LANG === "fa" ? "سایر" : "Other";
  const n = CC_NAMES[cc]; return n ? (n[LANG] || n.en) : cc;
};
// تشخیصِ کشور: ۱) پرچمِ ایموجی (🇩🇪 = دقیق‌ترین؛ ساب‌ها تقریباً همیشه دارند)
// ۲) کدِ ۲-حرفی که واقعاً در CC_NAMES باشد (کلماتی مثل VLESS/DNS/USِ داخل USA را
//    قبلاً کشور می‌گرفت و «USA نوشته ولی آلمان بود» می‌شد)
const FLAG_RE = /[\u{1F1E6}-\u{1F1FF}][\u{1F1E6}-\u{1F1FF}]/u;
// کدِ کشور فقط وقتی معتبر است که دو حرفِ A-Z و در فهرستِ کشورها باشد. قبلاً هر رشته‌ای
// که سرور فرستاده بود («Netherlands»، «@کانال»، «13548»…) مستقیم به‌عنوانِ «کشور»
// گروه‌بندی می‌شد و لیست به ۸۰+ گروهِ آشغال می‌رسید.
const CC_OK = (cc) => FLAG_OK.test(cc) && !!CC_NAMES[cc];
// UK/GB یک کشورند؛ اگر جدا شوند دو گروهِ تکراری می‌سازند
const ccFix = (cc) => (cc === "UK" ? "GB" : cc);
// نگاشتِ نامِ کشور (انگلیسی/فارسی) → کد؛ برای ساب‌هایی که اسمشان پرچم ندارد
// ولی خودِ نامِ کشور را نوشته‌اند
const EN_NAME_CC = (() => {
  const m = {};
  for (const [cc, n] of Object.entries(CC_NAMES)) { m[n.en.toLowerCase()] = ccFix(cc); m[n.fa] = ccFix(cc); }
  Object.assign(m, { "usa":"US", "united states":"US", "uk":"GB", "united kingdom":"GB",
    "uae":"AE", "south korea":"KR", "korea":"KR", "hong kong":"HK" });
  return m;
})();
const CC_NAME_RE = new RegExp("\\b(" + Object.keys(EN_NAME_CC)
  .filter(k => /^[a-z][a-z ]*$/i.test(k)).sort((a, b) => b.length - a.length)
  .map(k => k.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|") + ")\\b", "i");
function countryOf(r) {
  if (CC_OK(r.cc)) return ccFix(r.cc);
  if (r._cc === undefined) r._cc = ccCompute(r);
  return r._cc;
}
// محاسبهٔ کشور — نتیجه روی خودِ ردیف کش می‌شود؛ با ۱۳هزار کانفیگ، زدنِ دوبارهٔ
// regex روی همهٔ اسم‌ها در هر render گران بود.
function ccCompute(r) {
  const name = String(r.name);
  const fm = name.match(FLAG_RE);
  if (fm) {
    // 🇩🇪 → DE (regional indicator → حرف)
    const cc = String.fromCodePoint(...[...fm[0]].map(c => c.codePointAt(0) - 0x1F1E6 + 65));
    if (CC_NAMES[cc]) return cc;
  }
  const m = name.match(/\b([A-Z]{2})\b/g);
  if (m) { const hit = m.find(x => CC_NAMES[x]); if (hit) return ccFix(hit); }
  // آخرین شانس: نامِ کاملِ کشور داخلِ remark (مثلِ «Netherlands» یا «Germany · Frankfurt»)
  const nm = name.match(CC_NAME_RE);
  if (nm) { const hit = EN_NAME_CC[nm[1].toLowerCase()]; if (hit) return hit; }
  return "??";
}

// گروه‌بندی per کشور: یک ردیف per کشور، بهترین کانفیگِ کارآمد داخلش. کشورِ همه‌مرده → غیب.
// کانفیگ‌های دستیِ خودت (از حافظه‌ی محلی؛ مستقل از ترتیبِ بارگذاری)
function mineLinks() {
  try { return new Set(JSON.parse(localStorage.getItem("manual") || "[]")); }
  catch (e) { return new Set(); }
}

function groupedRows(mine) {
  const g = {};
  // mine از renderList پاس داده می‌شود (یک‌بار parse در هر render)
  for (const r of S.rows) {
    if (r.link === "__relay__" || mine.has(r.link)) continue;
    const cc = countryOf(r);
    (g[cc] = g[cc] || { cc, configs: [] }).configs.push(r);
  }
  let arr = Object.values(g).map(x => {
    const working = x.configs.filter(r => r.ping != null && r.ping >= 0).sort((a, b) => pingOrder(a) - pingOrder(b));
    const tested = x.configs.filter(r => r.ping != null).length;
    const best = working[0] || null;
    return { cc: x.cc, count: x.configs.length, configs: x.configs,
             bestLink: best ? best.link : x.configs[0].link,
             bestPing: best ? best.ping : null,
             dead: (tested === x.configs.length && working.length === 0) };
  });
  // ⚠️ اگر «همهٔ» گروه‌ها مرده باشند، فیلتر کردن یعنی لیستِ کاملاً خالی — تجربهٔ
  // وحشتناک («سرورها حذف شدند!»). در این حالت فقط زنده‌ها اول، مرده‌ها ته با رنگ.
  const anyAlive = arr.some(x => !x.dead);
  if (anyAlive) arr = arr.filter(x => !x.dead);
  arr.sort((a, b) => {
    const da = a.dead ? 1 : 0, db = b.dead ? 1 : 0;      // مرده‌ها ته
    if (da !== db) return da - db;
    return (a.bestPing != null && a.bestPing >= 0 ? a.bestPing : 1e9)
         - (b.bestPing != null && b.bestPing >= 0 ? b.bestPing : 1e9);
  });
  return arr;
}

// تعدادِ ردیفِ ساخته‌شده در هر کشورِ باز؛ بقیه با «نمایشِ بیشتر» (DOMِ سبک)
const OPEN_PAGE = 40;

function renderList() {
  const el = $("#serverList"); el.innerHTML = "";
  BEST_PING = computeBestPing();
  // نگاشتِ لینک→ردیف یک‌بار ساخته می‌شود؛ قبلاً برای هر کشور یک find روی کلِ
  // ۱۳هزار ردیف می‌زد (O(کشور × کانفیگ)) که هنگام تست CPU می‌خورد.
  const byLink = new Map(S.rows.map(r => [r.link, r]));   // یک‌بار برای همهٔ ردیف‌ها، نه برای هر ردیف
  const remembered = rememberedSet();

  // ── «تازه‌ها»: در پس‌زمینه و جدا از تستِ ۹۰تایی پیدا شده‌اند ──
  let freshRows = freshGet().map(f => ({ f, r: byLink.get(f.link) })).filter(x => x.r);
  if (S.filter) freshRows = freshRows.filter(x => String(x.r.name).toLowerCase().includes(S.filter));
  if (freshRows.length) {
    const head0 = document.createElement("div");
    head0.className = "grp-head";
    head0.textContent = `${LANG === 'fa' ? 'تازه‌ها' : 'Fresh'} (${freshRows.length})`;
    head0.title = LANG === 'fa'
      ? 'مستقل از «تست همه»: هر بار ۲۰ کانفیگِ هرگزتست‌نشده تست می‌شود و زنده‌ها اینجا می‌آیند'
      : 'Independent of Test all: 20 never-tested configs are checked in the background';
    el.appendChild(head0);
    for (const { f, r } of freshRows) {
      const p = (r.ping != null && r.ping >= 0) ? r.ping : f.ping;
      const d = document.createElement("div");
      d.className = "srv fresh" + (r.link === S.sel ? " sel" : "");
      const _freshIdx = freshRows.filter(x => countryOf(x.r) === countryOf(r)).findIndex(x => x.r.link === r.link) + 1;
      const _freshLabel = ccName(countryOf(r)) + " " + _freshIdx;
      d.innerHTML = `<span class="ping ${pingClass(p)}">${p}ms</span>
                     <span class="srv-name" title="${esc(r.name)}">${esc(_freshLabel)}</span>
                     <span class="flag">${flagOf(countryOf(r))}</span>`;
      d.onclick = () => selectServer(r.link);
      d.ondblclick = () => { selectServer(r.link); toggleConnect(); };
      el.appendChild(d);
    }
    const sep0 = document.createElement("div");
    sep0.className = "grp-head";
    sep0.textContent = LANG === 'fa' ? 'همهٔ سرورها' : 'All servers';
    el.appendChild(sep0);
  }

  // ── بخشِ جدا برای کانفیگ‌های خودت (تکی، نه گروهیِ کشوری) تا گم نشوند ──
  const mineSet = mineLinks();
  if (mineSet.size) {
    let mineRows = S.rows.filter(r => mineSet.has(r.link));
    if (S.filter) mineRows = mineRows.filter(r => String(r.name).toLowerCase().includes(S.filter));
    if (mineRows.length) {
      const head = document.createElement("div");
      head.className = "grp-head";
      head.textContent = `${t("mc_added")} (${mineRows.length})`;
      el.appendChild(head);
      for (const r of mineRows) {
        const d = document.createElement("div");
        d.className = "srv mine" + (r.link === S.sel ? " sel" : "");
        d.innerHTML = `<span class="ping ${pingClass(r.ping)}">${stalePingText(r)}</span>
                       <span class="srv-name">${esc(r.name)}</span>
                       <span class="flag">${flagOf(countryOf(r))}</span>`;
        d.onclick = () => selectServer(r.link);
        d.ondblclick = () => { selectServer(r.link); toggleConnect(); };
        el.appendChild(d);
      }
      const sep = document.createElement("div");
      sep.className = "grp-head";
      sep.textContent = t("t_srv");
      el.appendChild(sep);
    }
  }

  let groups = groupedRows(mineSet);
  if (S.filter) groups = groups.filter(x => ccName(x.cc).toLowerCase().includes(S.filter) || x.cc.toLowerCase().includes(S.filter));
  for (const x of groups) {
    const sel = x.configs.some(c => c.link === S.sel);
    const open = S.open.has(x.cc);
    const box = document.createElement("div");
    box.className = "srv-group" + (open ? " open" : "");
    const d = document.createElement("div");
    // گروهِ همه‌مرده (فقط وقتی همهٔ لیست مرده است نمایش داده میشود) با محوشدگی
    d.className = "srv srv-head" + (sel ? " sel" : "") + (x.dead ? " deadgrp" : "");
    const star = remembered.has(x.bestLink) ? `<span class="star" title="${LANG==='fa'?'برای نتِ تو کار کرد':'works for your net'}"></span>` : "";
    const bestRow = x.bestLink && byLink.get(x.bestLink);
    // نامِ بهترین سرورِ کشور — حتی وقتی ردیف بسته است دیده می‌شود
    // نام‌ها به‌صورتِ «کشور ۱، کشور ۲، …» ساخته می‌شوند تا به‌جای اسمِ آشغالِ کانفیگ،
    // نامِ تمیز و قابلِ فهم نشان داده شود (بهترین = شمارهٔ ۱).
    const bestName = x.dead ? "" : (ccName(x.cc) + " 1");
    const pingLabel = x.dead ? (LANG === 'fa' ? "✕" : "✕") : (bestRow ? stalePingText(bestRow) : pingText(x.bestPing));
    // ردیفِ کشور = فقط چهار چیزِ ضروری: پرچم، نام، پینگ، فلش. نامِ «بهترین سرور»
    // به خطِ جداگانه رفت تا هم شلوغ نباشد و هم کلیک روی آن کشور را باز نکند.
    d.innerHTML = `<span class="flag">${flagOf(x.cc)}</span>
                   <span class="srv-name">${star}${esc(ccName(x.cc))} <span class="cnt">${x.count}</span></span>
                   <span class="ping ${x.dead ? 'bad' : pingClass(x.bestPing)}">${pingLabel}</span>
                   <span class="caret">▸</span>`;
    // کلیک روی ردیفِ کشور = باز/بسته کردنِ همان کشور (مثلِ ویندسکرایب) + انتخابِ بهترین
    d.onclick = () => {
      if (S.open.has(x.cc)) { S.open.delete(x.cc); S.page.delete(x.cc); } else S.open.add(x.cc);
      selectCountry(x);
    };
    // دابل‌کلیک = کشور باز بماند و به بهترین وصل شو
    d.ondblclick = () => { S.open.add(x.cc); selectCountry(x); toggleConnect(); };
    box.appendChild(d);
    // «بهترین سرور» — یک خطِ جداگانه و آرام، فقط وقتی کشور بسته است.
    // کلیک روی همین خط فقط همان سرور را انتخاب می‌کند و کشور را باز نمی‌کند
    // (دابل‌کلیک = اتصال) — قبلاً هر کلیکی کلِ لیست را باز می‌کرد.
    if (!open && !x.dead && x.bestLink && bestName) {
      const bl = document.createElement("div");
      bl.className = "srv-best-line" + (x.bestLink === S.sel ? " on" : "");
      bl.title = LANG === 'fa' ? "روی این سرور برو (دابل‌کلیک = اتصال)" : "Use this server (double-click = connect)";
      bl.innerHTML = `<span class="best-lbl">${LANG === 'fa' ? "بهترین" : "best"}</span>
                      <span class="best-name">${esc(bestName)}</span>
                      <span class="best-ping">${esc(pingLabel)}</span>`;
      bl.onclick = (e) => { e.stopPropagation(); selectServer(x.bestLink); };
      bl.ondblclick = (e) => { e.stopPropagation(); selectServer(x.bestLink); toggleConnect(); };
      box.appendChild(bl);
    }
    // ── همهٔ سرورهای آن کشور: زنده‌ها اول (کمترین پینگ)، بعد تست‌نشده‌ها، آخر مرده‌ها ──
    if (open) {
      // صفحه‌بندیِ داخلِ کشور: با ۱۳هزار کانفیگ، ساختنِ کلِ DOMِ یک کشورِ شلوغ
      // رابط را کند می‌کرد. ۴۰ ردیف اول کافی است؛ بقیه با یک کلیک.
      const sorted = x.configs.slice().sort((a, b) => pingOrder(a) - pingOrder(b));
      const shownN = Math.min(sorted.length, S.page.get(x.cc) || OPEN_PAGE);
      for (let k = 0; k < shownN; k++) {
        const r = sorted[k];
        const sub = document.createElement("div");
        sub.className = "srv-sub" + (r.link === S.sel ? " sel" : "") + (r.ping != null && r.ping < 0 && r.ping !== -2 ? " dead" : "");
        const _subLabel = ccName(x.cc) + " " + (k + 1);
        const jit = (r.jitter && r.jitter > 0)
          ? ` <i class="jit" title="${LANG==='fa'?'ناپایداری (جیتر)':'jitter'}">±${r.jitter}</i>` : "";
        sub.innerHTML = `<span class="ping ${pingClass(r.ping)}">${stalePingText(r)}</span>
                         <span class="kbps">${kbpsText(r)}${jit}</span>
                         <span class="srv-name" title="${esc(r.name)}">${esc(_subLabel)}</span>`;
        sub.onclick = (e) => { e.stopPropagation(); selectServer(r.link); };
        sub.ondblclick = (e) => { e.stopPropagation(); selectServer(r.link); toggleConnect(); };
        box.appendChild(sub);
      }
      if (sorted.length > shownN) {
        const more = document.createElement("div");
        more.className = "srv-sub more-row";
        more.textContent = `${LANG === 'fa' ? 'نمایشِ بیشتر' : 'Show more'} (${sorted.length - shownN})`;
        more.onclick = (e) => { e.stopPropagation(); S.page.set(x.cc, shownN + OPEN_PAGE); renderList(); };
        box.appendChild(more);
      }
    }
    el.appendChild(box);
  }
  $("#serverCount").textContent = `${groups.length} ${LANG === 'fa' ? 'کشور' : 'countries'}`;
}

function selectCountry(x) {
  S.sel = x.bestLink; S.selCc = x.cc; S.selBestPing = x.bestPing;
  renderHero(); renderList(); updateConnect();
}

// انتخابِ یک لینکِ مشخص (برای test_all/connect_best)
function selectServer(link) {
  S.sel = link;
  const r = S.rows.find(x => x.link === link);
  if (r) { S.selCc = countryOf(r); S.selBestPing = r.ping; }
  renderHero(); renderList(); updateConnect();
}

// ---------- نصبِ هسته ----------
// Release installers bundle pinned cores. This is the verified fallback for
// source/portable builds and for a damaged or incomplete installation.
async function installMissingCores(missing) {
  if (!missing || !missing.length) return;
  S.installingCores = true;
  const testButton = $("#btnTest");
  if (testButton) testButton.textContent = LANG === "fa" ? "لغو دانلود هسته" : "Cancel core download";
  let unlisten = null;
  if (TAURI && window.__TAURI__?.event?.listen) {
    try {
      unlisten = await window.__TAURI__.event.listen("core_install_progress", (event) => {
        const d = event.payload || {};
        const mb = (Number(d.downloaded || 0) / 1048576).toFixed(1);
        const total = d.total == null ? "" : " / " + (Number(d.total) / 1048576).toFixed(1) + " MB";
        const pct = d.percent == null ? "" : ` (${Math.round(d.percent)}%)`;
        status(LANG === "fa" ? `دانلود ${d.core || "هسته"}: ${mb} MB${total}${pct}` : `Downloading ${d.core || "core"}: ${mb} MB${total}${pct}`);
      });
    } catch (_) {}
  }
  try {
    status(LANG === "fa" ? "در حال دانلود و اعتبارسنجی هسته‌ها؛ برای لغو دکمهٔ تست را بزن" : "Downloading and verifying cores; press Test to cancel");
    await call("install_cores");
    const remains = await call("cores_status");
    if (remains && remains.length) throw new Error(LANG === "fa" ? `نصب کامل نشد: ${remains.join("، ")}` : `Core installation incomplete: ${remains.join(", ")}`);
  } finally {
    S.installingCores = false;
    if (typeof unlisten === "function") { try { unlisten(); } catch (_) {} }
    if (testButton) testButton.textContent = S.testing ? t("stop_test") : t("testAll");
  }
}

// ---------- اتصال ----------
// اتصالِ واقعی با رعایتِ حالت (پراکسی / TUN / گیم). قبلاً Fragment و Routing
// مستقیم connect صدا می‌زدند و کاربر را بی‌خبر از TUN می‌انداختند بیرون.
async function doConnect(link) {
  // VPeeN لینکِ کانفیگ نیست؛ شبکهٔ رایگانِ VeePN است
  if (link === "__vpeen__") { status(t("ae_starting")); await call("connect_vpeen"); return; }
  // نصبِ هسته فقط در «تست همه» نباید پنهان باشد؛ اتصال مستقیم هم preflight می‌شود.
  const missing = await call("cores_status");
  if (missing && missing.length) {
    const ask = LANG === 'fa'
      ? `هستهٔ ${missing.join(" و ")} نصب نیست. برای اتصال باید آن را از منبع رسمی دانلود و SHA-256 آن را بررسی کنم. دانلود انجام شود؟`
      : `Missing core: ${missing.join(", ")}. Shabgard must download it from the official source and verify its SHA-256. Download now?`;
    if (!window.confirm(ask)) throw new Error(LANG === 'fa' ? "هسته نصب نیست؛ اتصال لغو شد" : "Core is missing; connection cancelled");
    await installMissingCores(missing);
  }
  const mode = connMode();
  // قاعده‌های per-app فقط در TUN/گیم واقعاً اعمال می‌شوند (در پراکسیِ سیستم هسته
  // نامِ برنامه را نمی‌بیند) — پس آنجا فرستاده هم نمی‌شوند.
  if (mode === "tun" || mode === "game") {
    let apps = [];
    try { apps = JSON.parse(localStorage.getItem("pa_rules") || "[]"); } catch (e) {}
    status(t(mode === "game" ? "game_starting" : "tun_starting"));
    await call("connect_tun", { link, game: mode === "game", bypass: bypassNow(),
      boost: mode === "game", gameExe: localStorage.getItem("game_exe") || "", apps,
      fragment: fragNow(), mux: muxNow() });
    status(t(mode === "game" ? "game_connected" : "tun_connected"));
  } else {
    await call("connect", { link, fragment: fragNow(), bypass: bypassNow(), mux: muxNow() });
    status(t("connected_lbl"));
  }
}

// وصل‌شدنِ دوباره با تنظیماتِ جدید (تعویضِ Fragment یا Routing وسطِ اتصال)
async function reconnectCurrent() {
  // رله لینکِ کانفیگ نیست؛ connect با آن خطا می‌دهد
  if (!S.connected || !S.sel || String(S.sel).startsWith("__")) return;
  S.busy = true; updateConnect(); renderHero();
  try {
    await doConnect(S.sel);
    S.connectedAt = Date.now(); S.exitInfo = null; S.onId = S.sel;
    call("exit_info").then(info => {
      if (S.connected && info && info.country) { S.exitInfo = info; renderHero(); }
    }).catch(() => {});
  } catch (e) {
    S.connected = false; S.connectedAt = null; S.onId = null;
    status(t("failed") + " " + e);
  }
  S.busy = false; updateConnect(); renderHero();
}

function updateConnect() {
  const b = $("#connectBtn"), l = $("#connectLabel");
  b.classList.remove("connected","busy","idle","notready");
  if (S.busy){ b.classList.add("busy"); l.textContent=t("connecting"); b.title = t("cancel_hint"); }
  else if (S.connected){ b.classList.add("connected"); l.textContent=t("connected_lbl"); }
  else if (S.sel){ b.classList.add("notready"); l.textContent=t("connect"); }
  else { b.classList.add("idle"); l.textContent=t("pickfirst"); }
  const bd = $("#badge");
  bd.classList.toggle("on", S.connected);
  $("#badgeText").textContent = S.connected ? t("on") : t("off");
  // دکمهٔ رله هم همیشه با واقعیت هم‌قدم باشد (تعریفش پایین‌تر است ولی hoist می‌شود)
  try { paintRelay(); } catch (e) {}
  try { paintAether(); } catch (e) {}
  refreshOpts();   // Fragment/Mux واقعاً اعمال شدند یا نه (از خودِ موتور می‌پرسد)
}

// وضعیتِ واقعیِ بهینه‌سازی‌ها از موتور — نه حدسِ رابط
async function refreshOpts() {
  const el = $("#optBadges"); if (!el) return;
  if (!S.connected) { el.innerHTML = ""; return; }
  if (refreshOpts._busy) return;
  refreshOpts._busy = true;
  try {
    const st = await call("opts_state");
    if (!S.connected) { el.innerHTML = ""; return; }
    const chip = (name, on) => `<span class="opt-badge ${on ? "on" : ""}">${name} — ${esc(on ? t("applied") : t("not_applied"))}</span>`;
    el.innerHTML = chip("Fragment", !!st[0]) + chip("Mux", !!st[1]);
  } catch (e) { el.innerHTML = ""; }
  finally { refreshOpts._busy = false; }
}

// لینک‌های بیرونی را در مرورگرِ سیستم باز کن
document.addEventListener("click", (e) => {
  const a = e.target.closest("a.lnk");
  if (!a) return;
  e.preventDefault();
  const url = a.getAttribute("href");
  if (TAURI) call("open_url", { url }); else window.open(url, "_blank");
});

async function toggleConnect() {
  // اگر در حالِ اتصال است، این کلیک یعنی «کنسل» (دیگر زردِ گیرکرده نداریم)
  if (S.busy) {
    if (S.installingCores) {
      // Core download can happen while an older VPN session is still active.
      // Cancel only the installation and preserve that session's UI/state.
      try { await call("cancel_core_install"); } catch (e) {}
      S.busy = false;
      status(t("cancelled")); updateConnect(); renderHero();
      return;
    }
    try { await call("cancel_connect"); } catch (e) {}
    try { await call("disconnect"); } catch (e) {}
    S.busy = false; S.connected = false; S.connectedAt = null; S.exitInfo = null;
    status(t("cancelled")); updateConnect(); renderHero();
    return;
  }
  if (!S.connected && !S.sel) return;
  // اگر تب/سرورِ دیگری روشن است و کاربر چیزِ جدیدی انتخاب کرده، مستقیم سوییچ کن
  // (موتور اول اتصالِ قبلی را قطع می‌کند؛ فقط یکی همیشه روشن می‌ماند)
  const switching = S.connected && S.sel && S.sel !== S.onId;
  S.busy = true; updateConnect(); status(t("please_wait"));
  try {
    if (S.connected && !switching) {
      await call("disconnect"); S.connected = false; S.connectedAt = null; S.exitInfo = null; S.onId = null; status(t("disconnect")); renderHero();
    } else {
      await doConnect(S.sel);
      S.connected = true; S.connectedAt = Date.now(); S.exitInfo = null; S.onId = S.sel; renderHero();
      call("exit_info").then(info => {
        if (S.connected && info && info.country) {
          // ⚠️ برچسبِ کشورِ کانفیگ (از پرچم ساب تلگرامی) اغلب غلط است — مثلاً
          // سرور US با مسیرِ آلمان. کشورِ *واقعی* خروجی معیار است.
          if (info.cc && S.selCc && info.cc !== S.selCc) {
            const row = S.rows.find(r => r.link === S.sel);
            if (row) { row.cc = info.cc; }
            S.selCc = info.cc;
          }
          S.exitInfo = info; renderHero();
        }
      }).catch(() => {});
      // در حالتِ گیم، به‌جای ادعا عددِ واقعی بده: مستقیم بهتر است یا از تونل؟
      if (connMode() === "game") {
        call("route_advice").then(a => {
          // tunnel_ms = -1 یعنی اندازه‌گیری نشد؛ قبلاً «از تونل -1ms» چاپ می‌شد
          if (!a || a.direct_ms <= 0 || a.tunnel_ms <= 0) return;
          const msg = a.better === "direct" ? t("adv_direct") : a.better === "tunnel" ? t("adv_tunnel") : t("adv_same");
          status(msg.replace("{d}", a.direct_ms).replace("{t}", a.tunnel_ms));
        }).catch(() => {});
      }
    }
  } catch (e) { S.connected = false; S.onId = null; S.connectedAt = null; status(t("failed") + " " + e); }
  S.busy = false; updateConnect(); renderHero();
}
$("#connectBtn").onclick = toggleConnect;

// ---------- دکمه‌ها ----------
// ══════════════════════════════════════════════════════════════════════════
//  تطبیقِ نت — «شبیه‌ساز»
//  گیت‌هاب هر کانفیگِ تأییدشده را برچسب زده (manifest.json: پروتکل، پورت،
//  transport، REALITY، پشتِ CDN بودن، UDP لازم است یا نه). اینجا آن برچسب‌ها
//  را با نتیجه‌ی تحلیلِ نتِ خودت تطبیق می‌دهیم و کانفیگ‌های بی‌فایده را از تست
//  کنار می‌گذاریم — به‌جای تستِ ۴۰۰ کانفیگ، ۳۰ تا. این همان چیزی است که
//  دیتای تو را می‌خورد.
//  صادقانه: گیت‌هاب فیلترینگِ ایران را نمی‌بیند (سرورش بیرون است)، پس نمی‌تواند
//  بگوید کدام از داخلِ ایران باز می‌شود؛ ولی این تطبیق ۹۰٪ گزینه‌های محکوم‌به‌شکست
//  را حذف می‌کند.
// ══════════════════════════════════════════════════════════════════════════
// manifest — آدرس base64 تا از رشته‌های ساده قابل‌خواندن نباشد
const MANIFEST_URL = atob("aHR0cHM6Ly9yYXcuZ2l0aHVidXNlcmNvbnRlbnQuY29tL21ydDBwMGwvY29uZmlnLWNsb3VkL21haW4vbWFuaWZlc3QuanNvbg==");
let MANIFEST = null;

function netProbe() {
  try { return JSON.parse(localStorage.getItem("netprobe") || "null"); } catch (e) { return null; }
}

// امتیازِ تناسبِ یک کانفیگ با نتِ کاربر (بزرگ‌تر = بهتر). null یعنی اصلاً نمی‌ارزد.
function fitScore(f, probe) {
  if (!probe) return 0;
  let s = 0;
  // hysteria2/tuic روی UDP کار می‌کنند — اگر UDP بسته است، محکوم به شکست‌اند
  if (f.udp) {
    if (probe.quic === true) s += 40;   // فقط handshake واقعی QUIC می‌تواند امتیاز قطعی بدهد
    else if (probe.udp_dns) s += 5;     // فقط DNS روی UDP جواب داده؛ برای TUIC/Hysteria اثبات نیست
    else s -= 5;                        // آزمون UDP ناموفق/نامشخص است؛ کانفیگ را زودهنگام حذف نکن
  }
  // فیلترینگ روی SNI → REALITY جواب می‌دهد، TLSِ ساده معمولاً نه
  if (probe.sni_anomaly === true) { if (f.re) s += 30; else if (f.tls) s -= 15; }
  else if (f.re) s += 8;
  // اگر IPهای کلادفلر مستقیم جواب می‌دهند، کانفیگ‌های پشتِ CDN روی این نت خوب‌اند
  if (f.cdn) s += probe.cdn_ok ? 22 : -8;
  // پورت‌هایی که روی نتِ کاربر واقعاً باز دیده شده‌اند
  const ports = probe.ports || [];
  if (ports.length) s += ports.includes(f.p) ? 15 : -10;
  // f.ms از رانرِ گیتهاب (آمریکا) اندازه گرفته شده — از ایران بی‌ربط است
  // فقط سرورهایی که گیتهاب هم نتوانست بهشان وصل شود (ms خیلی بالا) حذف می‌شوند
  if (typeof f.ms === "number" && f.ms > 2000) return null;
  return s;
}

async function loadManifest() {
  if (MANIFEST) return MANIFEST;
  try {
    // timeout کوتاه — گیت‌هاب در ایران/قطعیِ نت معمولا در دسترس نیست؛ بدونِ این،
    // دکمهٔ «تست همه» تا تایم‌اوتِ طولانیِ مرورگر قفل می‌ماند.
    const r = await fetch(MANIFEST_URL, { cache: "no-store", signal: AbortSignal.timeout(8000) });
    const j = await r.json();
    MANIFEST = new Map((j.configs || []).map(c => [c.u, c]));
  } catch (e) { MANIFEST = new Map(); }
  return MANIFEST;
}

// همهٔ کانفیگ‌ها را برای تست مرتب می‌کند (نه فقط ۹۰ تا):
// کانفیگ‌های دستیِ خودت اول، بعد ناشناخته‌های manifest (سرورهای تازه) و
// کاندیدهای تأییدشدهٔ مناسبِ نت به‌صورتِ یکی‌درمیان — تا دستهٔ اول هم تازه‌ها را
// داشته باشد و هم بهترین‌های شناخته‌شده. خروجی null = «همه را تست کن».
async function rankForMyNet(rows) {
  const probe = netProbe();
  if (!probe) return null;                       // هنوز تحلیل نکرده — همه را تست کن
  const man = await loadManifest();
  if (!man.size) return null;
  const mine = mineLinks();
  const scored = [];
  const fresh = [];                              // در manifest نیست = سرورِ تازه یا سابِ خودت
  for (const r of rows) {
    const f = man.get(String(r.link).split("#")[0]);
    if (!f) { fresh.push(r); continue; }
    const sc = fitScore(f, probe);
    if (sc === null) continue;                   // محکوم به شکست روی این نت
    scored.push([sc, r]);
  }
  scored.sort((a, b) => b[0] - a[0]);
  const known = scored.map(x => x[1]);
  const freshQ = fresh.filter(r => mine.has(r.link)).concat(fresh.filter(r => !mine.has(r.link)));
  const out = [];
  let fi = 0, ki = 0;
  const HALF = 45;                               // هر دستهٔ ۹۰تایی: ۴۵ تازه + ۴۵ شناخته‌شده
  while (fi < freshQ.length || ki < known.length) {
    for (let n = 0; n < HALF && fi < freshQ.length; n++) out.push(freshQ[fi++]);
    for (let n = 0; n < HALF && ki < known.length; n++) out.push(known[ki++]);
  }
  if (out.length < 8) return null;               // داده کم است — سخت‌گیری نکن
  return out;
}

$("#btnTest").onclick = async (e) => {
  // During core installation this button cancels only the download.
  if (S.installingCores) {
    try { await call("cancel_core_install"); } catch (e) {}
    status(LANG === "fa" ? "درخواستِ لغوِ دانلود ثبت شد…" : "Core download cancellation requested…");
    return;
  }
  // Test cancellation must never stop an already connected VPN session.
  if (S.testing) {
    S.testCancel = true;
    try { await call("cancel_test"); } catch (e) {}
    status(t("test_stopped"));
    return;
  }
  const all = S.rows.filter(r => r.link !== "__relay__");
  if (!all.length) { status(LANG==='fa'?"سروری برای تست نیست":"No servers"); return; }
  // ── تستِ هوشمند ── سروری که کمتر از ۱۲ ساعت پیش سالم اندازه‌گیری شده
  // دوباره تست نمی‌شود (صرفه‌جویی در دیتا و زمان). Shift+کلیک = تستِ کامل.
  const force = !!(e && e.shiftKey);
  const c0 = loadPingCache();
  const skip = new Set();
  if (!force) {
    const now0 = Date.now();
    for (const r of all) {
      const c = c0[r.link];
      if (c && c.p >= 0 && now0 - c.t < 12 * 3600 * 1000) {
        r.ping = c.p; r.kbps = c.k || 0; r.jitter = c.j || 0; r.stale = false;
        skip.add(r.link);
      }
    }
  }
  // A missing core must abort before the engine can mark every server dead.
  let miss;
  try { miss = await call("cores_status"); }
  catch (e) {
    status((LANG === "fa" ? "بررسیِ نصبِ هسته‌ها ناموفق بود؛ تست شروع نشد: " : "Could not check installed cores; test was not started: ") + e);
    return;
  }
  if (miss && miss.length) {
    const ask = LANG==='fa'
      ? `هستهٔ ${miss.join(" و ")} نصب نیست. برای تست واقعی باید نسخهٔ رسمی دانلود و SHA-256 آن بررسی شود. دانلود انجام شود؟`
      : `Missing core: ${miss.join(", ")}. A real test requires downloading the official core and verifying its SHA-256. Download now?`;
    if (!window.confirm(ask)) {
      status(LANG==='fa' ? "بدونِ هسته تست ممکن نیست؛ سرورها مرده علامت نخوردند" : "Cannot test without the core; servers were not marked dead");
      return;
    }
    try { await installMissingCores(miss); }
    catch (err) { status(t("failed") + " " + err); return; }
  }
  S.testing = true; S.testCancel = false; $("#btnTest").textContent = t("stop_test");
  const todo = all.filter(r => !skip.has(r.link));
  if (!todo.length) {
    S.testing = false; $("#btnTest").textContent = t("testAll");
    status(t("cached_skip").replace("{n}", String(all.length)));
    renderList(); return;
  }
  status(t("matching_net"));
  const ranked = await rankForMyNet(todo);
  const list = ranked || todo;
  if (ranked) status(t("matched_n").replace("{n}", ranked.length).replace("{all}", todo.length));
  // دسته‌های ۹۰تایی: اگر دسته‌ای هیچ سرورِ زنده‌ای نداشت، دستهٔ بعدی تست می‌شود
  // و همین‌طور ادامه می‌دهد تا اولین سرورِ دارای پینگ پیدا شود (یا لیست تمام شود).
  const BATCH = 90;
  const total = Math.ceil(list.length / BATCH);
  const tested = new Set();
  let cancelled = false, batchNo = 0;
  try {
    // اگر تستِ پس‌زمینهٔ «۲۰ تازه» در جریان باشد، اول آن تمام شود
    await withTestLock(async () => {
    for (let b = 0; b < total; b++) {
      if (S.testCancel) { cancelled = true; break; }
      const cfgs = list.slice(b * BATCH, b * BATCH + BATCH);
      if (!cfgs.length) break;
      batchNo = b + 1;
      S.testLinks = cfgs.map(r => r.link);
      cfgs.forEach(r => r.ping = null);         // در حال تست
      renderList();
      status(LANG==='fa'
        ? `دستهٔ ${batchNo}/${total} — تست ${cfgs.length} سرور…`
        : `Batch ${batchNo}/${total} — testing ${cfgs.length}…`);
      let pings = [];
      const tb0 = Date.now();
      try { pings = await call("test_all", { links: S.testLinks, pingOnly: false }); }
      catch (e) { status(t("failed") + " " + e); cancelled = true; break; }
      // تستِ دیگری اسلاتِ هسته را گرفته بود → این دسته را «مرده» ثبت نکن
      if (pings.length && pings.every(p => testPing(p) < 0) && Date.now() - tb0 < 1500) {
        status(LANG==='fa' ? "تستِ دیگری در جریان بود — دوباره بزن" : "Another test was running — try again");
        cancelled = true; break;
      }
      if (S.testCancel) { cancelled = true; break; }
      // اگر eventی جا ماند، نتیجهٔ نهایی را از خروجیِ فرمان بگیر
      cfgs.forEach((r, i) => { const p = pings[i]; if (r.ping == null) r.ping = testPing(p); r.kbps = testKbps(p); r.jitter = testJitter(p); });
      cfgs.forEach(r => tested.add(r.link));
      // کش فقط با نتیجهٔ کاملِ هر دسته به‌روز شود
      updatePingCache(S.testLinks, pings.map(testPing), pings.map(testJitter));
      rememberWorking(cfgs.filter(r => r.ping >= 0).map(r => r.link));
      try { localStorage.setItem("last_test_at", String(Date.now())); } catch (e) {}
      renderList();
      const alive = cfgs.filter(r => r.ping != null && r.ping >= 0).length;
      const stoppedEarly = pings.some(p => testPing(p) === -2);   // موتور به سقفِ سرورِ خوب/بودجه رسید
      if (alive === 0 || stoppedEarly) break;   // batchِ مرده یا موتور متوقف شد → تمام
    }
    });
  } finally {
    S.testing = false; $("#btnTest").textContent = t("testAll");
  }
  const testedRows = S.rows.filter(r => tested.has(r.link));
  if (!cancelled) { updateDaily5(testedRows); }
  renderList(); if (S.sel) selectServer(S.sel);
  const ok = testedRows.filter(r => r.ping != null && r.ping >= 0).length;
  const skippedTxt = skip.size ? (LANG==='fa' ? ` · ${skip.size} از کش (تازه)` : ` · ${skip.size} from cache (fresh)`) : "";
  status(cancelled ? t("test_stopped")
    : (LANG==='fa' ? `تست تمام شد — ${ok} سرورِ کارآمد از ${testedRows.length} تست‌شده (${batchNo} دسته)${skippedTxt}`
                   : `Done — ${ok} working out of ${testedRows.length} tested (${batchNo} batches)${skippedTxt}`));
};
$("#btnRefresh").onclick = () => loadServers();

// ---------- کنترلِ برنامه‌ها (per-app) — بازنویسی‌شده ----------
// قاعده در localStorage: "<مقدار>:<mode>:<kind>"
//   mode = p (از تونل) | d (مستقیم) | b (بلاک)
//   kind = n (نامِ پروسه، chrome.exe) | p (مسیرِ کامل — برای UWP و exeهای تکراری)
// ⚠️ مسیرِ ویندوز خودش «:» دارد (C:\…)، پس تجزیه باید از راست انجام شود.
// نسخهٔ قبلی از چپ split می‌کرد و «C:\Program Files\x\app.exe:p:p» را به val="C"
// تبدیل می‌کرد؛ نتیجه: قاعده‌های مسیری هیچ‌وقت اعمال نمی‌شدند.
let paRules = [];
try {
  const v = JSON.parse(localStorage.getItem("pa_rules") || "[]");
  if (Array.isArray(v)) paRules = v.filter(x => typeof x === "string");
} catch (e) { paRules = []; }

let PA_APPS = [];        // فهرستِ کاملِ exeهای سیستم (از Rust)
let paFilter = "run";    // all | run | mine (پیش‌فرض: فقط در حالِ اجرا)
let paShown = 60;
let paLoading = false, paLoaded = false;

const PA_SEG = ["s", "p", "d", "b"];
const PA_LABEL = { s: "pap_system", p: "pa_proxy", d: "pa_direct", b: "pa_block" };

function paSave() { try { localStorage.setItem("pa_rules", JSON.stringify(paRules)); } catch (e) {} }

// قاعده‌های قدیمی (با حروفِ کوچک) را با فهرستِ تازهٔ اسکن تصحیح می‌کند، چون
// xray/sing-box به بزرگیِ نامِ پروسه حساس‌اند (Discord.exe ≠ discord.exe).
function paFixCases() {
  if (!PA_APPS.length) return;
  const byExe = new Map(), byPath = new Map();
  PA_APPS.forEach(a => {
    if (a.exe) byExe.set(String(a.exe).toLowerCase(), a);
    if (a.path) byPath.set(String(a.path).toLowerCase(), a);
  });
  let changed = false;
  paRules = paRules.map(r => {
    const p = paSplit(r); if (!p) return r;
    const v = p.val.trim();
    const lv = v.toLowerCase();
    let app = null;
    if (p.kind === "p") app = byPath.get(lv); else app = byExe.get(lv);
    if (!app) return r;
    const newVal = (p.kind === "p" ? (app.path || app.exe) : (app.exe || app.path || v)).trim();
    if (newVal && newVal !== v) { changed = true; return newVal + ":" + p.mode + ":" + p.kind; }
    return r;
  });
  if (changed) paSave();
}

function paSplit(rule) {
  const i = rule.lastIndexOf(":");
  if (i < 0) return null;
  const j = rule.lastIndexOf(":", i - 1);
  if (j < 0) return null;
  const kind = rule.slice(i + 1).trim();
  const mode = rule.slice(j + 1, i).trim();
  const val = rule.slice(0, j);
  if (!val || (kind !== "n" && kind !== "p") || !/^[pdb]$/.test(mode)) return null;
  return { val, mode, kind };
}

function paRuleFor(app) {
  const path = (app.path || "").toLowerCase(), exe = (app.exe || "").toLowerCase();
  for (const r of paRules) {
    const p = paSplit(r); if (!p) continue;
    const v = p.val.trim().toLowerCase();
    if (p.kind === "p" ? v === path : v === exe) return p;
  }
  return null;
}

// حالتِ یک برنامه را می‌گذارد (قاعدهٔ قبلی‌اش — هر دو نوع — پاک می‌شود)
function paSet(app, mode) {
  const path = (app.path || "").toLowerCase(), exe = (app.exe || "").toLowerCase();
  paRules = paRules.filter(r => {
    const p = paSplit(r); if (!p) return true;
    const v = p.val.trim().toLowerCase();
    return !((p.kind === "p" && v === path) || (p.kind === "n" && v === exe));
  });
  if (mode !== "s") {
    const val = (app.path || app.exe || "").trim();
    if (val) paRules.push(val + ":" + mode + ":" + (app.path ? "p" : "n"));
  }
  paSave(); renderPa();
  // تغییرِ قاعده وسطِ اتصال → بلافاصله دوباره وصل شو تا کانفیگِ در حالِ اجرا هم به‌روز شود
  // (وگرنه قاعدهٔ قبلی — مثلاً بلاک — همچنان فعال می‌ماند و برنامه باز نمی‌شود).
  if (typeof S !== "undefined" && S.connected && typeof reconnectCurrent === "function") {
    reconnectCurrent().catch(e => { try { status(t("failed") + " " + e); } catch (_) {} });
  }
}

// فهرستِ نمایش = همهٔ exeهای سیستم + قاعده‌هایی که برنامه‌شان در فهرست نیست
function paEntries() {
  const seen = new Set(), out = [];
  PA_APPS.forEach(a => {
    if (a.path) seen.add(a.path.toLowerCase());
    if (a.exe) seen.add(a.exe.toLowerCase());
    out.push(a);
  });
  for (const r of paRules) {
    const p = paSplit(r); if (!p) continue;
    const v = p.val.trim().toLowerCase();
    if (seen.has(v)) continue;
    seen.add(v);
    const base = (p.kind === "p" ? p.val.split("\\").pop() : p.val) || p.val;
    out.push({ name: base.replace(/\.exe$/i, ""), exe: base.toLowerCase(),
               path: p.kind === "p" ? p.val : "", running: false, store: false, source: "rule" });
  }
  return out;
}

// per-app فقط در TUN/گیم واقعاً اعمال می‌شود. در پراکسیِ سیستم صادقانه بگو و
// یک‌کلیک راهِ درست را بده — قبلاً قاعده‌ها بی‌صدا بی‌اثر بودند و کاربر فکر
// می‌کرد «کروم مستقیم شده»، در حالی که هیچ چیز عوض نشده بود.
function paPaintModeNote() {
  const el = $("#paModeNote"); if (!el) return;
  const m = connMode();
  if (m === "tun" || m === "game") {
    el.className = "pa-mode-note ok";
    el.innerHTML = `<svg class="ic"><use href="#ic-check"/></svg><span>${esc(t("pa_tun_ok"))}</span>`;
    return;
  }
  el.className = "pa-mode-note warn";
  el.innerHTML = `<svg class="ic"><use href="#ic-alert"/></svg><span>${esc(t("pa_tun_missing"))}</span>` +
                 `<button class="btn mini" id="paToTun">${esc(t("pa_tun_btn"))}</button>`;
  const b = $("#paToTun");
  if (b) b.onclick = async () => {
    try { localStorage.setItem("mode", "tun"); } catch (e) {}
    const ms = $("#modeSel"); if (ms) ms.value = "tun";
    updateModeHint();
    closeM("#paModal");
    if (S.connected && S.sel && !String(S.sel).startsWith("__")) await reconnectCurrent();
    else status(t("pa_tun_ready"));
  };
}

function renderPa() {
  const list = $("#paList"); if (!list) return;
  try { paPaintModeNote(); } catch (e) {}
  const search = $("#paSearch");
  if (search) search.placeholder = t("pap_search");
  const q = ((search && search.value) || "").trim().toLowerCase();
  const all = paEntries().map(a => ({ a, rule: paRuleFor(a) }));
  const hit = all.filter(({ a, rule }) => {
    if (paFilter === "run" && !a.running) return false;
    if (paFilter === "mine" && !rule) return false;
    if (!q) return true;
    return (a.name || "").toLowerCase().includes(q)
        || (a.exe || "").toLowerCase().includes(q)
        || (a.path || "").toLowerCase().includes(q);
  });
  // شمارشِ قاعده‌ها
  const cnt = { p: 0, d: 0, b: 0 };
  all.forEach(({ rule }) => { if (rule) cnt[rule.mode]++; });
  const sum = $("#paSum");
  if (sum) sum.innerHTML =
    `<span>${esc(t("pap_tunnel_n").replace("{n}", cnt.p))}</span>` +
    `<span>${esc(t("pap_direct_n").replace("{n}", cnt.d))}</span>` +
    `<span>${esc(t("pap_block_n").replace("{n}", cnt.b))}</span>` +
    `<span style="opacity:.6">${esc(t("pap_total").replace("{n}", all.length))}</span>`;

  list.innerHTML = "";
  if (!hit.length) {
    list.innerHTML = `<div class="empty">${esc(paLoading ? t("pap_scanning")
      : (all.length ? t("pap_none") : t("pap_empty")))}</div>`;
  }
  for (const { a, rule } of hit.slice(0, paShown)) {
    const mode = rule ? rule.mode : "s";
    const seg = PA_SEG.map(m =>
      `<button class="seg-btn${m === mode ? " on " + m : ""}" data-m="${m}">${esc(t(PA_LABEL[m]))}</button>`
    ).join("");
    const d = document.createElement("div");
    d.className = "pa-app";
    d.innerHTML = `<div class="pa-meta">
        <div class="pa-name"><span>${esc(a.name || a.exe)}</span>
          ${a.running ? '<i class="pa-dot"></i>' : ""}
          ${a.store ? '<span class="pa-tag">Store</span>' : ""}</div>
        <div class="pa-path" title="${esc(a.path || a.exe)}">${esc(a.path || a.exe)}</div>
      </div>
      <div class="pa-seg">${seg}</div>`;
    d.querySelectorAll(".seg-btn").forEach(b => b.onclick = () => paSet(a, b.dataset.m));
    list.appendChild(d);
  }
  const more = $("#paMore");
  if (more) more.style.display = hit.length > paShown ? "" : "none";
}

async function paLoad(force) {
  if (paLoading) return;
  const btn = $("#paScan");
  paLoading = true;
  if (btn) btn.disabled = true;
  renderPa();
  status(t("pap_scanning"));
  try {
    const apps = await call("list_apps", { force: !!force });
    PA_APPS = Array.isArray(apps) ? apps : [];
    paFixCases();
    paLoaded = true;
    status(t("pap_found").replace("{n}", PA_APPS.length));
  } catch (e) {
    PA_APPS = [];
    status(t("failed") + " " + e);
  }
  paLoading = false;
  if (btn) btn.disabled = false;
  renderPa();
}

const paScanBtn = $("#paScan");
if (paScanBtn) paScanBtn.onclick = () => paLoad(true);

// پیش‌فرضِ گیمینگ: برنامه‌های رایجِ گیمرها/صوتی را «از تونل» می‌گذارد.
// این اپ‌ها (Discord/Spotify/Steam/Rockstar/FiveM/...) معمولاً از پراکسیِ ویندوز
// پیروی نمی‌کنند، پس در عمل فقط در حالتِ TUN/گیم واقعاً از تونل رد می‌شوند —
// پیامِ راهنما کاربر را به TUN/گیم هدایت می‌کند.
const GAMING_APPS = ["Discord.exe", "Spotify.exe", "steam.exe", "steamwebhelper.exe",
  "EpicGamesLauncher.exe", "SocialClubHelper.exe", "RockstarService.exe",
  "FiveM.exe", "Battle.net.exe", "Origin.exe", "EADesktop.exe",
  "GalaxyClient.exe", "upc.exe", "LeagueClient.exe", "VALORANT.exe"];
function paApplyGamingDefaults() {
  for (const exe of GAMING_APPS) {
    const found = PA_APPS.find(a => (a.exe || "").toLowerCase() === exe.toLowerCase());
    const app = found || { name: exe.replace(/\.exe$/i, ""), exe: exe, path: "" };
    const path = (app.path || "").toLowerCase(), ex = (app.exe || "").toLowerCase();
    paRules = paRules.filter(r => {
      const p = paSplit(r); if (!p) return true;
      const v = p.val.trim().toLowerCase();
      if (p.kind === "p" && path && v === path) return false;
      if (p.kind === "n" && v === ex) return false;
      return true;
    });
    const val = (app.path || app.exe || "").trim();
    if (val) paRules.push(val + ":p:" + (app.path ? "p" : "n"));
  }
  paSave(); renderPa();
  if (typeof S !== "undefined" && S.connected && typeof reconnectCurrent === "function") {
    reconnectCurrent().catch(e => { try { status(t("failed") + " " + e); } catch (_) {} });
  } else {
    status(t("pa_gaming_applied").replace("{n}", GAMING_APPS.length));
  }
}
const paGamingBtn = $("#paGaming");
if (paGamingBtn) paGamingBtn.onclick = paApplyGamingDefaults;
const paSearchEl = $("#paSearch");
if (paSearchEl) paSearchEl.oninput = () => { paShown = 60; renderPa(); };
$$(".pa-chips .chip").forEach(c => c.onclick = () => {
  paFilter = c.dataset.f; paShown = 60;
  $$(".pa-chips .chip").forEach(x => x.classList.toggle("on", x === c));
  renderPa();
});
const paMoreBtn = $("#paMoreBtn");
if (paMoreBtn) paMoreBtn.onclick = () => { paShown += 60; renderPa(); };

// افزودنِ دستی (برنامه‌ای که در فهرست نبود: نامِ exe یا مسیرِ کامل)
const paAddBtn = $("#paAdd");
if (paAddBtn) paAddBtn.onclick = () => {
  const el = $("#paName");
  const raw = ((el && el.value) || "").trim();
  const mode = $("#paMode").value;
  if (!raw) return;
  if (raw.includes("\\")) {                       // مسیرِ کامل → قاعدهٔ مسیری
    let path = raw;
    // حلِ بزرگیِ حروف از فهرستِ اسکن (اگر موجود باشد)
    const hit = PA_APPS.find(a => (a.path || "").toLowerCase() === path.toLowerCase());
    if (hit && hit.path) path = hit.path;
    const exe = path.split("\\").pop();
    paSet({ name: exe.replace(/\.exe$/i, ""), exe: exe, path: path }, mode);
  } else {                                        // فقط نام → قاعدهٔ نامی
    let name = raw.toLowerCase().endsWith(".exe") ? raw : raw + ".exe";
    const hit = PA_APPS.find(a => (a.exe || "").toLowerCase() === name.toLowerCase());
    if (hit && hit.exe) name = hit.exe;
    if (!/^[A-Za-z0-9._()\- ]+\.exe$/.test(name)) { status(t("pap_bad")); return; }
    paSet({ name: name.replace(/\.exe$/i, ""), exe: name, path: "" }, mode);
  }
  if (el) el.value = "";
};
renderPa();

// ---------- آپدیتِ خودکار از GitHub Releases ----------
let APP_VERSION = "1.40.0";
let pendingVersion = null;
async function checkAppUpdate() {
  const note = $("#updNote"), btn = $("#btnUpdate"), banner = $("#updBanner"), bannerText = $("#updBannerText"), bannerBtn = $("#updBannerBtn");
  if (!note) return;
  try {
    const v = await call("check_update");
    if (v) {
      pendingVersion = v;
      note.textContent = t("upd_available").replace("{v}", v);
      btn.style.display = "";
      if (banner) {
        banner.style.display = "";
        bannerText.textContent = t("upd_available").replace("{v}", v);
        banner.classList.remove("installing");
        const prog = banner.querySelector("#updProgress");
        if (prog) prog.style.display = "none";
        if (bannerBtn) bannerBtn.style.display = "";
        if (bannerBtn) {
          bannerBtn.onclick = async () => {
            // حالت دانلود: بنر می‌ماند، به نوار پیشرفت تبدیل می‌شود
            banner.classList.add("downloading");
            bannerBtn.style.display = "none";
            bannerText.textContent = "در حال دانلود…";
            const prog = banner.querySelector("#updProgress");
            const barFill = banner.querySelector("#updProgressBar");
            const progTxt = banner.querySelector("#updProgressTxt");
            if (prog) prog.style.display = "flex";
            if (barFill) { barFill.style.width = "0%"; }
            if (progTxt) progTxt.textContent = "0%";
            status(t("upd_downloading"));
            const fmtMB = (b) => (b / 1e6).toFixed(1) + " MB";
            if (TAURI && window.__TAURI__.event) {
              window.__TAURI__.event.listen("update_progress", (e) => {
                const data = e.payload || {};
                const stage = data.stage || "";
                const percent = data.percent ?? 0;
                const downloaded = data.downloaded ?? 0;
                const total = data.total ?? null;
                if (stage === "download") {
                  const bf = banner.querySelector("#updProgressBar");
                  const pt = banner.querySelector("#updProgressTxt");
                  if (bf) bf.style.width = Math.min(percent, 100) + "%";
                  if (pt) pt.textContent = total != null
                    ? Math.round(percent) + "% (" + fmtMB(downloaded) + " / " + fmtMB(total) + ")"
                    : Math.round(percent) + "%";
                } else if (stage === "install") {
                  banner.classList.add("installing");
                  bannerText.textContent = "در حال نصب…";
                  const pt = banner.querySelector("#updProgressTxt");
                  if (pt) pt.textContent = "100%";
                  const bf = banner.querySelector("#updProgressBar");
                  if (bf) { bf.style.transition = ""; bf.style.width = "100%"; }
                }
              });
            }
            try {
              await call("install_update");
            } catch (err) {
              status(t("failed") + " " + err);
              banner.classList.remove("installing", "downloading");
              bannerText.textContent = t("upd_available").replace("{v}", pendingVersion || "");
              if (bannerBtn) bannerBtn.style.display = "";
              const prog = banner.querySelector("#updProgress");
              if (prog) prog.style.display = "none";
            }
          };
        }
      }
      try {
        const notes = await call("update_notes");
        if (notes && notes.trim()) {
          const pre = document.createElement("pre");
          pre.className = "upd-notes";
          pre.style.cssText = "margin-top:8px;max-height:160px;overflow:auto;font-size:12px;white-space:pre-wrap;background:rgba(255,255,255,.04);padding:8px;border-radius:8px";
          pre.textContent = notes.trim().slice(0, 2000);
          const old = note.parentElement.querySelector(".upd-notes");
          if (old) old.remove();
          note.parentElement.appendChild(pre);
        }
      } catch (err) {}
    } else {
      note.textContent = t("upd_latest").replace("{v}", APP_VERSION);
      btn.style.display = "none";
      if (banner) banner.style.display = "none";
    }
  } catch (err) {
    note.textContent = t("upd_check_fail");
  }
}
const updBtn = $("#btnUpdate");
if (updBtn) updBtn.onclick = async () => {
  updBtn.disabled = true; status(t("upd_downloading"));
  try {
    await call("install_update");
  } catch (e) { status(t("failed") + " " + e); }
  updBtn.disabled = false;
};

// ── ابزارهای گیمینگ ──
const btnDiscordFix = $("#btnDiscordFix");
if (btnDiscordFix) btnDiscordFix.onclick = () => {
  // تماس/اسکرین‌شیرِ دیسکورد روی UDP است و در پراکسیِ سیستم کار نمی‌کند → TUN.
  // همهٔ نسخه‌های دیسکورد (stable/PTB/Canary) را «از تونل» می‌گذاریم تا چت، ویس با
  // هر ریجن، اسکرین‌شیر و گیف‌ها یک‌جا درست شوند. قاعده‌ها یک‌جا نوشته می‌شوند چون
  // paSet وسطِ هر تغییر وصل را ری‌استارت می‌کند (۴ بار قطع/وصل).
  const discordExes = ["Discord.exe", "DiscordPTB.exe", "DiscordCanary.exe", "DiscordDevelopment.exe"];
  try { localStorage.setItem("mode", "tun"); } catch (e) {}
  const ms = $("#modeSel"); if (ms) ms.value = "tun";
  try { updateModeHint(); } catch (e) {}
  try { paPaintModeNote(); } catch (e) {}
  for (const exe of discordExes) {
    const found = (typeof PA_APPS !== "undefined" ? PA_APPS : [])
      .find(a => (a.exe || "").toLowerCase() === exe.toLowerCase());
    const app = found || { name: exe.replace(/\.exe$/i, ""), exe: exe, path: "" };
    const path = (app.path || "").toLowerCase(), ex = (app.exe || "").toLowerCase();
    paRules = paRules.filter(r => {
      const p = paSplit(r); if (!p) return true;
      const v = p.val.trim().toLowerCase();
      return !((p.kind === "p" && path && v === path) || (p.kind === "n" && v === ex));
    });
    const val = (app.path || app.exe || "").trim();
    if (val) paRules.push(val + ":p:" + (app.path ? "p" : "n"));
  }
  paSave(); renderPa();
  if (S.connected && S.sel && !String(S.sel).startsWith("__")) {
    reconnectCurrent().catch(e => { try { status(t("failed") + " " + e); } catch (_) {} });
  } else {
    status(LANG === "fa" ? "✅ دیسکورد روی TUN تنظیم شد — چت، ویس، اسکرین‌شیر و گیف‌ها؛ حالا وصل شو"
                         : "✅ Discord set to TUN — chat, voice, screen share, GIFs; connect now");
  }
};

const btnDlAccel = $("#btnDlAccel");
if (btnDlAccel) btnDlAccel.onclick = () => {
  // شتاب‌دهندهٔ دانلود: اپ‌های دانلود را مستقیم (bypass) می‌گذارد تا از CDN با سرعتِ کامل بگیرند
  const dlApps = ["steam.exe", "steamwebhelper.exe", "EpicGamesLauncher.exe", "Origin.exe", "EADesktop.exe", "Battle.net.exe", "GalaxyClient.exe"];
  let n = 0;
  for (const exe of dlApps) {
    const app = { name: exe.replace(/\.exe$/i, ""), exe: exe, path: "" };
    if (typeof paSet === "function") { try { paSet(app, "d"); n++; } catch (e) {} }
  }
  try { localStorage.setItem("mux", "0"); } catch (e) {}   // Mux دانلود را کند می‌کند
  status((LANG === "fa" ? "✅ {n} اپِ دانلود روی «مستقیم» تنظیم شد — Mux خاموش" : "✅ {n} download apps set to direct — Mux off").replace("{n}", n));
};

const btnDnsTest = $("#btnDnsTest");
if (btnDnsTest) btnDnsTest.onclick = async () => {
  // The old 1.1.1.1/cdn-cgi/trace request only returned the public IP/location;
  // it did not test DNS resolvers or DNS leaks. Open the actual external test.
  status(LANG === "fa" ? "در حال بازکردن آزمون واقعی نشت DNS…" : "Opening the external DNS leak test…");
  try {
    await call("open_url", { url: "https://dnsleaktest.com/" });
    status(LANG === "fa" ? "آزمون در مرورگر باز شد؛ نتیجه را همان‌جا بررسی کن." : "The test opened in your browser; review the resolver results there.");
  } catch (e) {
    status(t("failed") + " " + e);
  }
};

// ── پشتیبان / بازیابی ──
const btnExport = $("#btnExport");
if (btnExport) btnExport.onclick = () => {
  try {
    const values = {};
    for (let i = 0; i < localStorage.length; i++) {
      const k = localStorage.key(i);
      if (!k || k === "relayCfg") continue; // Never export relay credentials.
      const value = localStorage.getItem(k);
      if (typeof value === "string") values[k] = value;
    }
    const backup = { app: "shabgard", schema: 1, createdAt: new Date().toISOString(), values };
    const blob = new Blob([JSON.stringify(backup, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url; a.download = "shabgard-backup.json";
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    status(LANG === "fa" ? "✅ پشتیبان تنظیمات رابط ذخیره شد" : "✅ UI settings backup saved");
  } catch (e) { status(t("failed") + " " + e); }
};
const btnImport = $("#btnImport");
const importFile = $("#importFile");
if (btnImport && importFile) {
  btnImport.onclick = () => importFile.click();
  importFile.onchange = async (e) => {
    const f = e.target.files && e.target.files[0];
    if (!f) return;
    try {
      if (f.size > 2 * 1024 * 1024) throw new Error(LANG === "fa" ? "فایل پشتیبان بیش از حد بزرگ است." : "Backup file is too large.");
      const parsed = JSON.parse(await f.text());
      let values;
      if (parsed && parsed.app === "shabgard" && parsed.schema === 1 &&
          parsed.values && typeof parsed.values === "object" && !Array.isArray(parsed.values)) {
        values = parsed.values;
      } else if (parsed && typeof parsed === "object" && !Array.isArray(parsed) &&
                 Object.values(parsed).every(v => typeof v === "string")) {
        // Backward compatibility with pre-schema Shabgard backups (flat key/value JSON).
        values = parsed;
      } else {
        throw new Error(LANG === "fa" ? "ساختار فایل پشتیبان معتبر نیست." : "Invalid backup format.");
      }
      const entries = Object.entries(values).filter(([k]) => k !== "relayCfg");
      if (entries.length > 512) throw new Error(LANG === "fa" ? "تعداد تنظیمات بیش از حد مجاز است." : "Too many backup entries.");
      for (const [k, value] of entries) {
        if (typeof k !== "string" || !k || k.length > 256 || typeof value !== "string" || value.length > 256 * 1024) {
          throw new Error(LANG === "fa" ? "یکی از موارد پشتیبان معتبر نیست." : "A backup entry is invalid.");
        }
      }
      // Estimate the projected merged size accurately: replaced keys must not
      // be counted twice, otherwise valid restores can be rejected near quota.
      let projectedChars = 0;
      for (let i = 0; i < localStorage.length; i++) {
        const k = localStorage.key(i);
        if (k !== null) projectedChars += k.length + (localStorage.getItem(k) || "").length;
      }
      for (const [k, value] of entries) {
        const oldValue = localStorage.getItem(k);
        if (oldValue !== null) projectedChars -= k.length + oldValue.length;
        projectedChars += k.length + value.length;
      }
      // localStorage is UTF-16; keep a conservative 4 MiB budget for WebView.
      if (projectedChars * 2 > 4 * 1024 * 1024) {
        throw new Error(LANG === "fa" ? "حجم تنظیمات از حد امن فضای ذخیره‌سازی بیشتر می‌شود." : "The merged settings exceed the safe storage budget.");
      }
      // localStorage has no transaction API; keep prior values so a quota/error
      // during import can roll back any keys already written in this attempt.
      const before = new Map(entries.map(([k]) => [k, localStorage.getItem(k)]));
      try {
        for (const [k, value] of entries) localStorage.setItem(k, value);
      } catch (writeError) {
        for (const [k, oldValue] of before) {
          try { oldValue === null ? localStorage.removeItem(k) : localStorage.setItem(k, oldValue); } catch (_) {}
        }
        throw writeError;
      }
      status(LANG === "fa" ? "✅ تنظیمات پشتیبان ادغام شد — صفحه را تازه کن" : "✅ Backup settings merged — reload the page");
    } catch (err) { status(t("failed") + " " + err); }
    importFile.value = "";
  };
}
// چک وقتی مودال تنظیمات باز می‌شود
const setBtn2 = $("#setBtn");
if (setBtn2) setBtn2.addEventListener("click", () => { setTimeout(checkAppUpdate, 400); });

// ---------- «کانفیگِ روز» — بعد از اولین تستِ موفق ظاهر می‌شود ----------
function renderDailyBtn() {
  const b = $("#btnDaily");
  if (!b) return;
  let has = false;
  try { has = !!JSON.parse(localStorage.getItem(DAILY_KEY) || "null"); } catch (e) {}
  b.style.display = has ? "" : "none";
  b.title = LANG==='fa' ? "کانفیگِ روز — ۵ سرورِ برتر برای فرستادن به دوستان"
                        : "Daily top-5 — send to friends";
}
$("#btnDaily").onclick = async () => {
  const txt = dailyText();
  if (!txt) { status(LANG==='fa'?"هنوز تستی انجام نشده":"Run a test first"); return; }
  await copyText(txt);
  status(LANG==='fa' ? "📋 کانفیگِ روز کپی شد — برای دوستات بفرست" : "Daily top-5 copied — share it");
};
// راست‌کلیک / نگه‌داشتن → QR برای اسکن با موبایل
const dailyBtn = $("#btnDaily");
if (dailyBtn) {
  dailyBtn.oncontextmenu = (e) => { e.preventDefault(); showDailyQr(); };
  dailyBtn.title += LANG==='fa' ? " (راست‌کلیک = QR)" : " (right-click = QR)";
}
function showDailyQr() {
  const d = (() => { try { return JSON.parse(localStorage.getItem(DAILY_KEY) || "null"); } catch(e){ return null; } })();
  if (!d || !d.list.length) { status(LANG==='fa'?"هنوز تستی انجام نشده":"Run a test first"); return; }
  // اولین سرور برتر در QR — موبایل با اسکن مستقیم import میکند
  const link = d.list[0].link;
  try {
    const qr = window.qrcode(0, "M");
    qr.addData(link); qr.make();
    const c = $("#qrCanvas"), ctx = c.getContext("2d");
    const count = qr.getModuleCount(), cell = Math.floor(260 / count), size = cell * count;
    c.width = size + 20; c.height = size + 20;
    ctx.fillStyle = "#fff"; ctx.fillRect(0, 0, c.width, c.height);
    ctx.fillStyle = "#000";
    for (let r = 0; r < count; r++) for (let col = 0; col < count; col++)
      if (qr.isDark(r, col)) ctx.fillRect(10 + col*cell, 10 + r*cell, cell, cell);
    $("#qrModal").classList.add("open");
  } catch (e) { status("QR: " + e); }
}
const qrClose = $("#qrClose");
if (qrClose) qrClose.onclick = () => $("#qrModal").classList.remove("open");
const qrModal = $("#qrModal");
if (qrModal) qrModal.onclick = (e) => { if (e.target.id === "qrModal") qrClose.click(); };

// ---------- ایمپورت از کلپ‌بورد — وقتی اپ فوکوس میگیرد لینک کانفیگ چک می‌شود ----------
let lastClipCheck = 0;
window.addEventListener("focus", async () => {
  if (Date.now() - lastClipCheck < 3000) return;   // جلوی اسپم
  lastClipCheck = Date.now();
  try {
    const txt = await navigator.clipboard.readText();
    if (!txt) return;
    const links = txt.split("\n").map(x => x.trim())
      .filter(x => /^(vless|vmess|trojan|ss|hysteria2?|hy2|tuic|anytls):\/\//i.test(x));
    if (!links.length) return;
    const fresh = links.filter(l => !manual.includes(l));
    if (!fresh.length) return;
    status(LANG==='fa' ? `${fresh.length} کانفیگ در کلپ‌بورد — «افزودن کانفیگ» را بزن تا اضافه شوند`
                       : `${fresh.length} config(s) in clipboard — press "Add" to import`);
    // متن آماده در باکس — کاربر فقط دکمه را میزند
    const box = $("#mcBox"); if (box && !box.value.trim()) box.value = fresh.join("\n");
  } catch (e) { /* اجازهٔ کلپ‌بورد نیست — مهم نیست */ }
});

$("#btnBest").onclick = () => {
  const best = S.rows.filter(r=>r.link!=="__relay__"&&r.ping>=0).sort((a,b)=>pingOrder(a)-pingOrder(b))[0];
  if(best){ selectServer(best.link); toggleConnect(); } else status(t("run_test_first"));
};
$("#search").oninput = (e) => { S.filter = e.target.value.trim().toLowerCase(); renderList(); };

$("#swMux").onchange = async e => {
  try { localStorage.setItem("mux", e.target.checked ? "1" : "0"); } catch (_) {}
  status(e.target.checked ? t("mux_on") : t("mux_off"));
  if (S.connected && S.sel) await reconnectCurrent();
};

$("#swFragment").onchange = async e => {
  try { localStorage.setItem("frag", e.target.checked ? "1" : "0"); } catch (_) {}
  // Fragment به هسته‌ی xray نیاز دارد. در حالتِ TUN هم اگر پروتکل TCP باشد،
  // اپ خودش یک xrayِ سبک جلوی sing-box می‌گذارد (زنجیره) و Fragment کار می‌کند.
  const sel = String(S.sel || "");
  const unsupported = /^(hysteria2|hy2|tuic|wg|anytls):\/\//i.test(sel)
    || /[?&]type=(kcp|mkcp|quic)\b/i.test(sel);
  if (e.target.checked && unsupported) {
    status(t("frag_no_effect"));
    return;   // چیزی که اثر ندارد، اتصالِ سالم را قطع نمی‌کند (فقط تنظیم ذخیره شد)
  }
  status(e.target.checked ? t("frag_on") : t("frag_off"));
  if (S.connected && S.sel) await reconnectCurrent();   // با رعایتِ حالت
};

// ---------- کانفیگِ من ----------
let manual = [], subs = [];
try { manual = JSON.parse(localStorage.getItem("manual") || "[]"); } catch(e){}
try { subs = JSON.parse(localStorage.getItem("subs") || "[]"); } catch(e){}
function saveMine(){ try { localStorage.setItem("manual", JSON.stringify(manual)); localStorage.setItem("subs", JSON.stringify(subs)); } catch(e){} }
$("#mcAdd").onclick = () => {
  const raw = $("#mcBox").value;
  const links = [];
  // کانفیگِ WireGuard (Windscribe / Proton / هر سرویسی که با اکانتِ خودت می‌دهد)
  if (/\[Interface\]/i.test(raw) && /\[Peer\]/i.test(raw)) {
    try {
      links.push("wg://" + btoa(unescape(encodeURIComponent(raw.trim()))));
    } catch (e) { status(t("wg_bad")); }
  } else {
    raw.split("\n").map(x => x.trim()).filter(x => x.includes("://")).forEach(x => links.push(x));
  }
  let added = 0;
  links.forEach(x => { if (!manual.includes(x)) { manual.push(x); added++; } });
  $("#mcBox").value = ""; saveMine(); renderMini();
  status(added ? (added + " " + t("mc_added_n")) : t("mc_none"));
};
const tgExtractBtn = $("#tgExtract");
if (tgExtractBtn) tgExtractBtn.onclick = () => {
  const raw = ($("#tgBox") && $("#tgBox").value) || "";
  const re = /((?:vless|vmess|trojan|ss|hysteria2|hy2|tuic|wg):\/\/[^\s<>"]+)/gi;
  const links = [];
  let m;
  while ((m = re.exec(raw)) !== null) links.push(m[1]);
  // WireGuard block
  if (/\[Interface\]/i.test(raw) && /\[Peer\]/i.test(raw)) {
    try { links.push("wg://" + btoa(unescape(encodeURIComponent(raw.trim())))); } catch (e) {}
  }
  let added = 0;
  links.forEach(x => { if (!manual.includes(x)) { manual.push(x); added++; } });
  if ($("#tgBox")) $("#tgBox").value = "";
  saveMine(); renderMini();
  status(added ? t("tg_found").replace("{n}", added) : t("tg_none"));
};
$("#subAdd").onclick = () => {
  const u = $("#subEntry").value.trim(); if(u&&!subs.includes(u)){subs.push(u);$("#subEntry").value="";saveMine();renderMini();status(t("sub_added"));}
};
function renderMini() {
  const m = $("#mcList"); m.innerHTML = manual.length ? "" : `<div class="empty">${esc(t("mc_empty"))}</div>`;
  manual.forEach((l,i)=>{ const d=document.createElement("div");d.className="mini";
    d.innerHTML=`<button class="x"></button><span>${esc(l.slice(0,54))}</span>`;
    d.querySelector(".x").onclick=()=>{manual.splice(i,1);saveMine();renderMini();loadServers();}; m.appendChild(d); });
  const s = $("#subList"); s.innerHTML = subs.length ? "" : `<div class="empty">${esc(t("sub_empty"))}</div>`;
  subs.forEach((u,i)=>{ const d=document.createElement("div");d.className="mini";
    d.innerHTML=`<button class="x"></button><span>${esc(u)}</span>`;
    d.querySelector(".x").onclick=()=>{subs.splice(i,1);saveMine();renderMini();}; s.appendChild(d); });
}

// ---------- بلک‌اوت (ویزاردِ راه‌اندازی + رله‌ی جدا) ----------
let WORKER_TPL = "", GAS_TPL = "", relayCfg = null, relayOn = false;

async function loadRelayTemplates() {
  try { WORKER_TPL = await (await fetch("relay/worker.js")).text(); } catch(e){ WORKER_TPL = "// worker.js پیدا نشد"; }
  try { GAS_TPL = await (await fetch("relay/Code.gs")).text(); } catch(e){ GAS_TPL = "// Code.gs پیدا نشد"; }
  regenRelay();
}
// آدرسِ Worker را به شکلِ استاندارد درمی‌آورد. کاربر ممکن است کاملِ آدرس را با
// https:// و اسلشِ آخر پیست کند (کارِ کاملاً طبیعی) — قبلاً قالب دوباره https://
// می‌گذاشت و «https://https://…» می‌شد و رله با «خطای DNS» می‌افتاد.
function normWorker(v) {
  const raw = String(v || "").trim();
  if (!raw) return "";
  try {
    const u = new URL(/^https?:\/\//i.test(raw) ? raw : `https://${raw}`);
    if (u.protocol !== "https:" || u.username || u.password || u.port ||
        u.pathname !== "/" || u.search || u.hash || !u.hostname ||
        !/^[a-z0-9.-]+$/i.test(u.hostname) || u.hostname.startsWith(".") || u.hostname.endsWith(".")) return "";
    return u.hostname.toLowerCase();
  } catch (_) { return ""; }
}

function regenRelay() {
  const key = $("#wzKey").value.trim();
  const wk  = normWorker($("#wzWorker").value);
  const workerHost = wk || "myworker.workers.dev";
  const safeWorker = JSON.stringify(workerHost);
  const safeKey = JSON.stringify(key);
  $("#workerCode").textContent = WORKER_TPL
    .replace('const DEFAULT_WORKER_URL = "myworker.workers.dev";', `const DEFAULT_WORKER_URL = ${safeWorker};`)
    .replace('const CONFIGURED_RELAY_AUTH_KEY = "STRONG_SECRET_KEY";', `const CONFIGURED_RELAY_AUTH_KEY = ${safeKey};`);
  if (key && wk) {
    $("#gasCode").textContent = GAS_TPL
      .replace('const AUTH_KEY = "STRONG_SECRET_KEY";', `const AUTH_KEY = ${safeKey};`)
      .replace('const WORKER_URL_RAW = "https://example.workers.dev";', `const WORKER_URL_RAW = ${JSON.stringify(`https://${wk}`)};`);
  } else {
    $("#gasCode").textContent = t("gas_fill_first");
  }
}
["wzKey","wzWorker"].forEach(id => $("#"+id).addEventListener("input", regenRelay));

async function copyText(textValue) {
  try { await navigator.clipboard.writeText(textValue); status(t("copied")); }
  catch(e){ status(t("copy_fail")); }
}
$("#copyWorker").onclick = () => copyText($("#workerCode").textContent);
$("#copyGas").onclick   = () => copyText($("#gasCode").textContent);

function relayReady(cfg) {
  relayCfg = cfg;
  $("#relayConnect").disabled = false;
  $("#relayState").textContent = t("relay_ready"); $("#relayHint").textContent = t("relay_press");
  $("#relayHint").textContent = t("relay_press");
}
// چند اکانت: هر خط (یا کاما) یک Script ID؛ تکراری‌ها یکی می‌شوند.
function parseScriptIds(v) {
  const out = [];
  String(v || "").split(/[\s,;]+/).forEach(s => {
    s = s.trim();
    if (s && /^[A-Za-z0-9_-]+$/.test(s) && !out.includes(s)) out.push(s);
  });
  return out;
}
$("#wzSave").onclick = async () => {
  const key = $("#wzKey").value.trim(), wk = normWorker($("#wzWorker").value), sids = parseScriptIds($("#wzScript").value);
  if (!key || !sids.length) { status(t("need_key_sid")); return; }
  if (!wk) { status(LANG === 'fa' ? "آدرس Worker معتبر نیست؛ فقط hostname معتبر HTTPS وارد کن" : "Invalid Worker host; enter a valid HTTPS hostname"); return; }
  if (key.length < 24) { status(LANG === 'fa' ? "کلید رله کوتاه است؛ یک کلید تصادفی حداقل ۲۴ کاراکتری بساز" : "Relay key is too short; use a random key with at least 24 characters"); return; }
  const cfg = { auth_key:key, worker:wk, script_ids:sids };
  // Keep the current session copy in sessionStorage and save a durable copy in
  // the app data folder (through Rust), not in persistent localStorage.
  sessionStorage.setItem("relayCfg", JSON.stringify(cfg));
  try {
    await call("save_relay_settings", { cfg: JSON.stringify(cfg) });
  } catch (e) {
    status(t("failed") + " " + e);
    return;
  }
  relayReady(cfg);
  status(t("relay_saved"));
};
// وضعیتِ دکمه‌ی رله را با واقعیت هماهنگ می‌کند
// وضعیتِ رله را از وضعیتِ واقعیِ اتصال حساب کن (نه از یک فلگِ جا‌مانده).
// باگِ قبلی: اگر رله وصل بود و کاربر از تبِ سرورها یک سرور وصل می‌کرد، relayOn هنوز
// true می‌ماند؛ دکمه «قطعِ رله» نشان می‌داد و زدنش اتصالِ تازه را قطع می‌کرد.
function relayIsOn() { return S.connected && S.sel === "__relay__"; }
function paintRelay() {
  const b = $("#relayConnect");
  if (!b) return;
  relayOn = relayIsOn();
  b.classList.toggle("on", relayOn);
  b.textContent = relayOn ? t("relay_disconnect") : t("relay_connect");
  $("#relayState").textContent = relayOn ? t("relay_on") : (relayCfg ? t("relay_ready") : t("relay_state0"));
  $("#relayHint").textContent = relayOn ? t("relay_on_hint") : (relayCfg ? t("relay_press") : t("relay_hint0"));
}

$("#relayConnect").onclick = async () => {
  if (!relayCfg || S.busy) return;
  const b = $("#relayConnect");
  b.disabled = true; S.busy = true; updateConnect();
  try {
    if (relayIsOn()) {
      await call("disconnect");
      relayOn = false; S.connected = false; S.connectedAt = null; S.exitInfo = null; S.onId = null;
      status(t("relay_conn_off"));
    } else {
      // رله چند ثانیه طول می‌کشد (ساختِ گواهی + پیدا کردنِ IP گوگل)
      status(t("relay_starting"));
      await call("connect_relay", {
        authKey: relayCfg.auth_key,
        scriptIds: relayCfg.script_ids || [],
      });
      relayOn = true;
      S.connected = true; S.connectedAt = Date.now(); S.sel = "__relay__"; S.onId = "__relay__"; S.selCc = "";
      status(t("relay_conn_ok"));
      call("exit_info").then(info => {
        if (S.connected && info && info.country) { S.exitInfo = info; renderHero(); }
      }).catch(() => {});
    }
  } catch (e) {
    relayOn = false; S.connected = false; S.connectedAt = null; S.onId = null;
    status(t("failed") + " " + e);
  }
  S.busy = false; b.disabled = false;
  paintRelay(); updateConnect(); renderHero();
};
function fillRelayFields(c) {
  $("#wzKey").value = c.auth_key || "";
  $("#wzWorker").value = c.worker || "";
  $("#wzScript").value = (c.script_ids || []).join("\n");
}

async function loadRelayCfg() {
  let cfg = null;
  try { const s = sessionStorage.getItem("relayCfg"); if (s) cfg = JSON.parse(s); } catch (_) {}
  // One-time migration: move any old localStorage copy into the durable app-data
  // store, then remove the persistent localStorage copy.
  try {
    const legacy = localStorage.getItem("relayCfg");
    if (legacy) {
      try {
        const old = JSON.parse(legacy);
        const migrated = { auth_key: old.auth_key || "", worker: old.worker || "", script_ids: old.script_ids || [] };
        if (!cfg && migrated.worker && migrated.script_ids.length) {
          cfg = migrated;
          sessionStorage.setItem("relayCfg", JSON.stringify(migrated));
        }
        if (migrated.auth_key && migrated.worker && migrated.script_ids.length) {
          await call("save_relay_settings", { cfg: JSON.stringify(migrated) });
        }
      } catch (_) {}
      localStorage.removeItem("relayCfg");
    }
  } catch (_) {}
  if (!cfg) {
    try {
      const saved = await call("load_relay_settings");
      if (saved) {
        const c = typeof saved === "string" ? JSON.parse(saved) : saved;
        if (c && c.worker && c.script_ids && c.script_ids.length) cfg = c;
      }
    } catch (_) {}
  }
  if (cfg) {
    fillRelayFields(cfg);
    if (cfg.auth_key && cfg.script_ids && cfg.script_ids.length) relayReady(cfg);
  }
  regenRelay();
}
loadRelayTemplates();
loadRelayCfg();

// ---------- تبِ VPeeN (شبکهٔ رایگانِ VeePN) ----------
const vpMode = () => localStorage.getItem("vp_mode") || "proxy";
const vpSameSel = () => aetherIsOn() && S.vpSel === (S.vpOnRegion || "") && vpMode() === (S.vpOnMode || "proxy");
function aetherIsOn() { return S.connected && S.sel === "__vpeen__"; }
function vpLocLabel(l) {
  const cc = String(l.cc || "").toUpperCase();
  const nm = (CC_NAMES[cc] ? (CC_NAMES[cc][LANG] || CC_NAMES[cc].en) : (l.country || cc));
  return { cc, text: nm + (l.city ? " · " + l.city : "") };
}
function vpPingTxt(p) {
  return p == null ? "…" : p < 0 ? t("ae_ping_fail") : p + "ms";
}
function renderVpList() {
  const el = $("#vpList"); if (!el) return;
  el.innerHTML = "";
  const addRow = (sel, ping, label, flag, onclick) => {
    const d = document.createElement("div");
    d.className = "srv" + (sel ? " sel" : "");
    d.innerHTML = `<span class="ping ${ping == null ? "unk" : pingClass(ping)}">${esc(vpPingTxt(ping))}</span>`
      + `<span class="srv-name">${esc(label)}</span><span class="flag">${flag}</span>`;
    d.onclick = onclick;
    d.ondblclick = () => { onclick(); setTimeout(() => { if (!S.busy) $("#aetherConnect").click(); }, 0); };
    el.appendChild(d);
  };
  addRow(!S.vpSel, S.vpPing.__auto, t("ae_auto"), "✨", () => {
    S.vpSel = ""; localStorage.removeItem("vp_region"); renderVpList(); paintAether();
  });
  if (S.vpLocs === null) {
    const d = document.createElement("div"); d.className = "grp-head"; d.textContent = t("ae_pinging"); el.appendChild(d);
    return;
  }
  if (!S.vpLocs.length) {
    const d = document.createElement("div"); d.className = "grp-head"; d.textContent = t("ae_locs_fail"); el.appendChild(d);
  }
  for (const l of S.vpLocs) {
    const { cc, text } = vpLocLabel(l);
    addRow(S.vpSel === l.region, S.vpPing[l.region], text, flagOf(cc), () => {
      S.vpSel = l.region; localStorage.setItem("vp_region", l.region); renderVpList(); paintAether();
    });
  }
}
async function vpLoadLocs(force) {
  S.vpLocs = null; renderVpList();
  try {
    const r = await call("vpeen_locations", { force: !!force });
    S.vpLocs = Array.isArray(r) ? r : [];
  } catch (e) { S.vpLocs = []; }
  renderVpList();
  if (S.vpLocs.length) vpPingAll();
}
async function vpPingAll() {
  if (S.vpPinging || !S.vpLocs || !S.vpLocs.length) return;
  S.vpPinging = true; S.vpPing = {};
  renderVpList(); status(t("ae_pinging"));
  try {
    const res = await call("vpeen_ping", { regions: S.vpLocs.map(l => l.region) });
    for (const pair of (res || [])) { if (Array.isArray(pair) && pair[0]) S.vpPing[pair[0]] = pair[1]; }
    const vals = Object.keys(S.vpPing).map(k => S.vpPing[k]).filter(v => v != null && v >= 0);
    S.vpPing.__auto = vals.length ? Math.min(...vals) : -1;
  } catch (e) { S.vpPing.__auto = -1; }
  S.vpPinging = false;
  renderVpList();
}
function paintAether() {
  const b = $("#aetherConnect");
  if (!b) return;
  const on = aetherIsOn();
  const same = on && vpSameSel();
  b.classList.toggle("on", same);
  b.textContent = same ? t("ae_disconnect") : t("ae_connect");
  $("#aetherState").textContent = on ? t("ae_on") : t("ae_state0");
  $("#aetherHint").textContent = on
    ? (vpMode() === "tun" ? t("ae_tun_on_hint") : t("ae_on_hint"))
    : t("ae_hint0");
  const pb = $("#vpPingBtn");
  if (pb) { pb.disabled = !!S.vpPinging || !S.vpLocs || !S.vpLocs.length; }
}
$("#vpPingBtn").onclick = () => { vpPingAll(); };
$("#aetherConnect").onclick = async () => {
  if (S.busy) return;
  const b = $("#aetherConnect");
  b.disabled = true; S.busy = true; updateConnect();
  try {
    if (aetherIsOn() && vpSameSel()) {
      await call("disconnect");
      S.connected = false; S.connectedAt = null; S.exitInfo = null; S.sel = null; S.onId = null; S.selCc = "";
      S.vpOnRegion = null; S.vpOnMode = null;
      status(t("ae_conn_off"));
    } else {
      status(t("ae_starting"));
      const reg = S.vpSel || null, mode = vpMode();
      await call("connect_vpeen", { region: reg, mode });
      S.connected = true; S.connectedAt = Date.now(); S.sel = "__vpeen__"; S.onId = "__vpeen__"; S.selCc = "";
      S.vpOnRegion = S.vpSel; S.vpOnMode = mode;
      status(t("ae_conn_ok"));
      call("exit_info").then(info => {
        if (S.connected && info && info.country) { S.exitInfo = info; renderHero(); }
      }).catch(() => {});
    }
  } catch (e) {
    S.connected = false; S.connectedAt = null; S.onId = null; S.vpOnRegion = null; S.vpOnMode = null;
    status(t("failed") + " " + e);
  }
  S.busy = false; b.disabled = false;
  paintAether(); updateConnect(); renderHero(); renderVpList();
};
$("#vpModeSel").onchange = async () => {
  localStorage.setItem("vp_mode", $("#vpModeSel").value);
  status($("#vpModeSel").value === "tun" ? t("ae_mode_tun") : t("ae_mode_proxy"));
  if (aetherIsOn()) {
    S.busy = true; updateConnect();
    try { await call("disconnect"); } catch (e) {}
    S.connected = false; S.connectedAt = null; S.exitInfo = null; S.onId = null; S.sel = null;
    S.vpOnRegion = null; S.vpOnMode = null;
    S.busy = false; status(t("ae_conn_off")); updateConnect(); renderHero();
  }
  paintAether();
};

// ---------- لاگِ پشت‌صحنه ----------
let logTimer = null;
async function refreshLog() {
  try {
    const lines = await call("get_log");
    const pre = $("#logPre");
    pre.textContent = (lines && lines.length) ? lines.join("\n") : t("log_empty");
    pre.scrollTop = pre.scrollHeight;
  } catch (e) {}
}
function openLog() {
  $("#logModal").classList.add("open");
  refreshLog();
  logTimer = setInterval(refreshLog, 1500);
}
$("#logClose").onclick = () => {
  $("#logModal").classList.remove("open");
  if (logTimer) { clearInterval(logTimer); logTimer = null; }
};
$("#logModal").onclick = (e) => { if (e.target.id === "logModal") $("#logClose").click(); };

// ---------- شروع ----------
function status(t){ $("#status").textContent = t; }
function logUi(m){ try { console.log("[shabgard] " + m); } catch(e){} }

// ---------- اسپارک‌لاینِ پینگ زنده — تاریخچهٔ جلسه در کاشی تأخیر ----------
const PING_HIST_MAX = 60;
let pingHist = [];
function pushPingHist(ms) {
  if (ms == null || ms < 0) return;
  pingHist.push(ms);
  if (pingHist.length > PING_HIST_MAX) pingHist.shift();
  drawPingSpark();
}
function drawPingSpark() {
  const c = $("#pingSpark"); if (!c || !pingHist.length) return;
  const ctx = c.getContext("2d");
  const w = c.width, h = c.height, n = pingHist.length;
  const max = Math.max(...pingHist, 100), min = Math.min(...pingHist);
  ctx.clearRect(0, 0, w, h);
  // رنگ بر اساس وضعیت (همان منطقِ نسبیِ pingClass)
  const avg = pingHist.reduce((a,b)=>a+b,0) / n;
  const acls = pingClass(Math.round(avg));
  ctx.strokeStyle = acls === "good" ? "#25c26e" : acls === "mid" ? "#e8a13a" : "#e05555";
  ctx.lineWidth = 1.5; ctx.beginPath();
  for (let i = 0; i < n; i++) {
    const x = (i / (PING_HIST_MAX - 1)) * w;
    const y = h - 3 - ((pingHist[i] - min) / Math.max(1, max - min)) * (h - 8);
    i ? ctx.lineTo(x, y) : ctx.moveTo(x, y);
  }
  ctx.stroke();
}
async function loadServers(opts) {
  const prevLinks = new Set((S.rows || []).map(r => r.link));
  status(t("fetching_servers"));
  try { S.rows = await call("list_servers", { subs: subs || [], manual: manual || [], game: connMode() === "game" }); }
  catch (e) { S.rows = []; status(t("fetch_fail") + " " + e); return; }
  if (!S.rows.length) {
    // ساب‌های عمومی روی بعضی نت‌ها کامل بسته‌اند؛ سکوت نکن — راهِ درست را بگو
    status(LANG==='fa'
      ? "هیچ سروری گرفته نشد — ساب‌ها در دسترس نیستند (اینترنت/فیلتر) یا از «کانفیگِ من» کانفیگِ خودت را اضافه کن"
      : "No servers fetched — subscriptions unreachable; add your own config in My Config");
    renderList(); return;
  }
  // کشِ تست: زنده‌های قبلی اول با پینگِ کهنه، مرده‌های کهنه حذف
  await applyPingCache(S.rows);
  renderList();
  status(`${S.rows.length} ${t("servers_word")} — ${t("press_test")}`);
  // آیا ساب تازه، کانفیگِ جدیدی آورده؟ → اگر کاربر وصل نیست یک‌بار خودکار تست کن
  const fresh = S.rows.filter(r => r.link !== "__relay__" && !prevLinks.has(r.link)).length;
  if (opts && opts.autoTest && fresh > 0 && !S.connected && !S.testing && !S.busy) {
    status(LANG==='fa' ? `${fresh} کانفیگِ تازه رسید — تستِ خودکار…` : `${fresh} new configs — auto-testing…`);
    $("#btnTest").click();
  }
}
$("#routeSel").onchange = async () => {
  localStorage.setItem("route", $("#routeSel").value);
  const on = $("#routeSel").value === "bypass";
  status(t("route_lbl") + " " + (on ? t("route_bypass") : t("route_global")));
  await reconnectCurrent();   // با رعایتِ حالت (TUN/گیم از TUN بیرون نمی‌افتد)
};
// تعویضِ حالتِ اتصال (پراکسی / TUN / گیم) — اگر وصل بودیم، قطع کن تا کاربر با حالتِ جدید دوباره وصل شود
$("#modeSel").onchange = async () => {
  localStorage.setItem("mode", $("#modeSel").value);
  updateModeHint();
  try { paPaintModeNote(); } catch (e) {}
  const m = connMode();
  status(m === "tun" ? t("mode_tun") : m === "game" ? t("mode_game") : t("mode_proxy"));
  if (S.connected) {
    S.busy = true; updateConnect();
    try { await call("disconnect"); } catch (e) {}
    S.connected = false; S.connectedAt = null; S.exitInfo = null; S.onId = null;
    S.busy = false; updateConnect(); renderHero();
  }
  // حالتِ گیم لیستِ مخصوصِ گیم (کم‌پینگ/کم‌جیتر) را می‌گیرد → لیست را تازه کن
  loadServers();
};
// ---------- تحلیل‌گرِ نت ----------
function anRow(ok, label, good, bad, unknown) {
  const known = ok === true || ok === false;
  const value = !known ? unknown : (ok ? good : bad);
  const cls = !known ? "neutral" : (ok ? "ok" : "no");
  return `<div class="an-row"><span class="an-k">${esc(label)}</span>` +
         `<span class="an-v ${cls}">${esc(value)}</span></div>`;
}
$("#btnAnalyze").onclick = async () => {
  $("#anModal").classList.add("open");
  if (S.connected || (TAURI && await call("is_connected").catch(() => false))) {
    $("#anBody").innerHTML = `<div class="an-wait">${esc(LANG === 'fa' ? "برای تحلیلِ اینترنتِ خودت، اول VPN را قطع کن؛ در حالت اتصال، تست‌ها از داخل تونل عبور می‌کنند." : "Disconnect the VPN first. While connected, these tests would measure the tunnel, not your underlying network.")}</div>`;
    return;
  }
  $("#anBody").innerHTML = `<div class="an-wait">${esc(t("an_running"))}</div>`;
  try {
    const p = await call("analyze_net");
    const yes = t("an_yes"), no = t("an_no");
    let h = "";
    h += anRow(p.udp_dns, t("an_udp"), yes, no);
    h += anRow(p.quic, t("an_quic"), yes, no, t("an_unknown"));
    // اگر TLSِ مستقیم اصلاً برقرار نشد، نمی‌شود گفت «تمیز» — همان DPI/بلاک است
    // (قبلاً روی نتِ بسته، tls_direct=false بود ولی این ردیف «تمیز» نشان می‌داد)
    h += anRow(p.sni_anomaly === null ? null : !p.sni_anomaly, t("an_sni"), t("an_clean"), t("an_dpi"), t("an_unknown"));
    h += anRow(p.dns_suspicious === null ? null : !p.dns_suspicious, t("an_dns"), t("an_clean"), t("an_poisoned"), t("an_unknown"));
    h += anRow(p.cdn_ok, t("an_cdn"), yes, no);
    h += anRow((p.ports || []).length > 0, t("an_ports"), (p.ports || []).join(LANG === "fa" ? "، " : ", ") || "—", "—");
    const tips = String(p.advice || "").split(",").filter(Boolean).map(k => t("adv_" + k)).filter(Boolean);
    if (tips.length) {
      h += `<div class="an-advice"><b>${esc(t("an_advice"))}</b><br>• ${tips.map(esc).join("<br>• ")}</div>`;
    }
    $("#anBody").innerHTML = h;
    // نتیجه را نگه دار تا انتخابِ کانفیگ هوشمندتر شود (و بعداً به گیت‌هاب برود)
    try { localStorage.setItem("netprobe", JSON.stringify(p)); } catch (e) {}
  } catch (e) {
    $("#anBody").innerHTML = `<div class="an-wait">${esc(t("failed") + " " + e)}</div>`;
  }
};
$("#anClose").onclick = () => $("#anModal").classList.remove("open");

// اسمِ فایلِ اجراییِ بازی (اختیاری) — برای بالا بردنِ اولویتش در گیم‌مود
const gameExeInp = $("#gameExe");
if (gameExeInp) gameExeInp.oninput = () => localStorage.setItem("game_exe", gameExeInp.value.trim());
// نتایجِ زنده‌ی تست (event از Rust)
if (TAURI && window.__TAURI__.event) {
  window.__TAURI__.event.listen("test_result", (e) => {
    const [i, ping, kbps] = e.payload || [];
    const link = S.testLinks && S.testLinks[i];
    if (!link) return;
    const r = S.rows.find(x => x.link === link);
    if (r) { r.ping = ping; r.kbps = kbps; scheduleRender(); }
  });
}
applyLang();
loadServers(); renderMini(); updateConnect(); detectNet();
renderDailyBtn();

// تحلیلِ نت را یک‌بار در روز خودکار بگیر (چند کیلوبایت) تا تطبیقِ کانفیگ کار کند
// و «تست همه» به‌جای صدها کانفیگ، فقط مناسب‌های نتِ تو را تست کند.
(async () => {
  if (!TAURI) return;
  // Network profile must be measured outside the VPN. Avoid storing tunnel egress
  // as the user's carrier profile after a tray-started or restored session.
  try { if (await call("is_connected")) return; } catch (e) { return; }
  const last = Number(localStorage.getItem("netprobe_at") || 0);
  if (Date.now() - last < 24 * 3600 * 1000 && netProbe()) return;
  try {
    const p = await call("analyze_net");
    if (p) { localStorage.setItem("netprobe", JSON.stringify(p)); localStorage.setItem("netprobe_at", String(Date.now())); }
  } catch (e) {}
})();

// ⚠️ تستِ خودکار هنگامِ باز شدن عمداً حذف شد: هر بار باز کردنِ اپ (یا بالا آمدنِ
// ویندوز در حالتِ سینی) موتورِ تست چند پروسهٔ xray/sing-box با ده‌ها اینباندِ محلی
// و صدها اتصال بالا می‌آورد و سیستم و نت را سنگین می‌کرد، بدونِ اینکه کاربر
// چیزی خواسته باشد. حالا تست فقط با دکمهٔ «تست همه» اجرا می‌شود.



// ---------- تنظیمات: ظاهر + زبان + لاگ (همه یک‌جا) ----------
function paintLangSeg() {
  document.querySelectorAll("#langSeg .seg-b").forEach(b =>
    b.classList.toggle("on", b.getAttribute("data-lang") === LANG));
}
$("#setBtn").onclick = async () => {
  renderThemeGrid(); paintLangSeg();
  try { const on = await call("autostart_get"); $("#swAutostart").checked = !!on; } catch (e) {}
  $("#setModal").classList.add("open");
};
$("#swAutostart").onchange = async (e) => {
  try { await call("autostart_set", { on: e.target.checked }); status(t(e.target.checked ? "start_on" : "start_off")); }
  catch (err) { e.target.checked = !e.target.checked; status(t("failed") + " " + err); }
};
$("#setClose").onclick = () => $("#setModal").classList.remove("open");
$("#setModal").onclick = (e) => { if (e.target.id === "setModal") $("#setClose").click(); };
document.querySelectorAll("#langSeg .seg-b").forEach(b => b.onclick = () => {
  LANG = b.getAttribute("data-lang");
  localStorage.setItem("lang", LANG);
  applyLang(); paintLangSeg(); renderThemeGrid();
  status(LANG === "fa" ? "زبان: فارسی" : "Language: English");
});
$("#openLog").onclick = () => { $("#setModal").classList.remove("open"); openLog(); };
paintLangSeg();


// تستِ ظرفیتِ پهنای باند (یک دانلودِ کوتاهِ واقعی از داخلِ تونل)
const bwBtn = $("#bwTest");
if (bwBtn) bwBtn.onclick = async () => {
  if (!S.connected) { status(t("bw_need_conn")); return; }
  bwBtn.disabled = true; status(t("bw_testing"));
  try {
    const [dn, up] = await call("bandwidth_test");
    if (dn > 0 || up > 0) {
      localStorage.setItem("bw_cap_dn", String(dn));
      localStorage.setItem("bw_cap_up", String(up));
      status(t("bw_done").replace("{d}", dn).replace("{u}", up));
    } else status(t("failed"));
  } catch (e) { status(t("failed") + " " + e); }
  bwBtn.disabled = false; paintTiles();
};


// ---------- نوارِ عنوانِ خودمان (چرومِ ویندوز خاموش است) ----------
(function () {
  if (!TAURI || !window.__TAURI__.window) return;
  const W = window.__TAURI__.window.getCurrentWindow();
  const set = (id, fn) => { const b = $(id); if (b) b.onclick = (e) => { e.stopPropagation(); fn(); }; };
  set("#wMin", () => W.minimize());
  set("#wMax", async () => { await W.toggleMaximize(); paintMax(); });
  set("#wClose", () => W.hide());          // ضربدر = رفتن به سینی (VPN وصل می‌ماند)
  async function paintMax() {
    try {
      const m = await W.isMaximized();
      const u = $("#wMax") && $("#wMax").querySelector("use");
      if (u) u.setAttribute("href", m ? "#ic-restore" : "#ic-max");
    } catch (e) {}
  }
  paintMax();
  // دابل‌کلیک روی نوار = بزرگ/کوچک
  const tb = document.querySelector(".titlebar");
  if (tb) tb.ondblclick = async (e) => {
    if (e.target.closest(".wnd") || e.target.closest(".icon-btn")) return;
    await W.toggleMaximize(); paintMax();
  };
})();


// ══════════════════════════════════════════════════════════════════════════
//  دراپ‌داونِ سفارشی — منوی بازشده‌ی <select> در WebView2 استایل نمی‌گیرد
//  (سفید و بیگانه با تم می‌شد). اینجا خودِ select برای منطق می‌ماند ولی
//  ظاهر و منو را خودمان می‌سازیم تا با هر ۷ تم هماهنگ باشد.
// ══════════════════════════════════════════════════════════════════════════
function enhanceSelect(sel) {
  if (!sel || sel.dataset.enhanced) return;
  sel.dataset.enhanced = "1";
  const wrap = sel.closest(".field-w") || sel.parentElement;
  wrap.classList.add("cs-wrap");
  const btn = document.createElement("button");
  btn.type = "button"; btn.className = "cs-btn";
  const menu = document.createElement("div");
  menu.className = "cs-menu";
  wrap.appendChild(btn); wrap.appendChild(menu);

  const paint = () => {
    const o = sel.options[sel.selectedIndex];
    btn.textContent = o ? o.text : "";
    menu.innerHTML = [...sel.options].map((op, i) =>
      `<div class="cs-item${i === sel.selectedIndex ? " on" : ""}" data-i="${i}">${esc(op.text)}</div>`).join("");
    menu.querySelectorAll(".cs-item").forEach(it => it.onclick = (e) => {
      e.stopPropagation();
      sel.selectedIndex = Number(it.getAttribute("data-i"));
      close(); paint();
      sel.dispatchEvent(new Event("change", { bubbles: true }));
    });
  };
  const close = () => { menu.classList.remove("open"); btn.classList.remove("open"); };
  const open = () => {
    document.querySelectorAll(".cs-menu.open").forEach(m => m.classList.remove("open"));
    document.querySelectorAll(".cs-btn.open").forEach(b => b.classList.remove("open"));
    menu.classList.add("open"); btn.classList.add("open");
  };
  btn.onclick = (e) => { e.stopPropagation(); menu.classList.contains("open") ? close() : open(); };
  document.addEventListener("click", close);
  // وقتی زبان/گزینه‌ها عوض شد، دوباره بکش
  sel._repaint = paint;
  paint();
}
function enhanceAllSelects() {
  ["#modeSel", "#routeSel"].forEach(id => {
    const el = $(id); if (!el) return;
    enhanceSelect(el);
    if (el._repaint) el._repaint();
  });
}
enhanceAllSelects();


// بازکردنِ اپ‌های Store/UWP روی پراکسیِ محلی (یک‌بار، با ادمین)
const uwpBtn = $("#btnUwp");
if (uwpBtn) uwpBtn.onclick = async () => {
  const warning = LANG === "fa"
    ? "این کار برای همهٔ بسته‌های Appx فعلیِ حساب ویندوز معافیت اتصال به localhost اضافه می‌کند و بخشی از جداسازی شبکه‌ای امنیتی آن‌ها را کاهش می‌دهد. فقط وقتی به آن نیاز داری ادامه بده.\n\nادامه می‌دهی؟"
    : "This adds localhost loopback exemptions to all current Appx packages for this Windows account and reduces part of their network isolation. Continue only if needed.\n\nContinue?";
  if (!window.confirm(warning)) return;
  uwpBtn.disabled = true; status(t("uwp_working"));
  try { await call("uwp_exempt"); status(t("uwp_done")); }
  catch (e) { status(t("failed") + " " + e); }
  uwpBtn.disabled = false;
};
const uwpRestoreBtn = $("#btnUwpRestore");
if (uwpRestoreBtn) uwpRestoreBtn.onclick = async () => {
  uwpRestoreBtn.disabled = true; status(t("uwp_restore_working"));
  try { await call("uwp_exempt_restore"); status(t("uwp_restore_done")); }
  catch (e) { status(t("failed") + " " + e); }
  uwpRestoreBtn.disabled = false;
};

// حریم خصوصی — پاک‌کردنِ لاگ فعالیت و داده‌های موقتِ محلی
// (فایل‌های دیسک از Rust + داده‌های حساسِ localStorage از این‌جا)
// کلیدهایی که «تنظیمات»اند نه رَد — بعد از پاک‌سازی برگردانده می‌شوند
const KEEP_LS = ["theme", "lang", "mode", "route"];
async function repairNet(btn, deep) {
  btn.disabled = true;
  try {
    const r = await call("repair_network", { deep });
    status(t(r === "restart" ? "fix_restart" : "fix_ok"));
  } catch (e) { status(t("failed") + " " + e); }
  btn.disabled = false;
}
const fixBtn = $("#btnFix"), deepBtn = $("#btnFixDeep");
if (fixBtn) fixBtn.onclick = () => repairNet(fixBtn, false);
if (deepBtn) deepBtn.onclick = () => {
  if (!deepBtn.dataset.sure) {
    deepBtn.dataset.sure = "1"; deepBtn.textContent = t("fix_sure");
    setTimeout(() => { delete deepBtn.dataset.sure; deepBtn.textContent = t("fix_deep"); }, 4000);
    return;
  }
  delete deepBtn.dataset.sure; deepBtn.textContent = t("fix_deep");
  repairNet(deepBtn, true);
};

const wipeBtn = $("#btnWipe");
if (wipeBtn) wipeBtn.onclick = async () => {
  wipeBtn.disabled = true;
  try {
    const [n, bytes] = await call("wipe_privacy");
    // کلیدهای محلی پاک شوند به‌جز تنظیماتِ ظاهری (ping_cache، ok_<isp>، daily5، netprobe و… همه رَدند)
    const keep = {};
    KEEP_LS.forEach(k => { const v = localStorage.getItem(k); if (v !== null) keep[k] = v; });
    localStorage.clear();
    Object.entries(keep).forEach(([k, v]) => localStorage.setItem(k, v));
    // Do not discard the live relay credentials while its child process is
    // connected; otherwise the user would lose the UI's disconnect control.
    if (!relayIsOn()) {
      sessionStorage.removeItem("relayCfg");
      relayCfg = null;
    }
    manual = []; subs = []; paRules = []; renderPa(); renderMini();
    paintRelay(); updateConnect();
    const kb = Math.max(1, Math.round(bytes / 1024));
    status(t("priv_done").replace("{n}", n).replace("{kb}", kb));
  } catch (e) { status(t("failed") + " " + e); }
  wipeBtn.disabled = false;
};

// خواندنِ نسخهٔ واقعی از خودِ اپ (نه عددِ ثابت)
(async () => {
  try {
    if (TAURI && window.__TAURI__ && window.__TAURI__.core) {
      const v = await window.__TAURI__.core.invoke("get_app_version");
      if (v) {
        APP_VERSION = v;
        const el = $("#appVersion");
        if (el) el.textContent = v;
      }
    }
  } catch (e) {}
})();

// Auto-check for updates on startup (after 2 seconds)
setTimeout(() => {
  if (TAURI) checkAppUpdate();
}, 2000);
