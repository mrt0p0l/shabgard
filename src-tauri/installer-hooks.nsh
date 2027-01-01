; شبگرد — هوک‌های نصابِ NSIS (Tauri v2: installerHooks)
;
; ۱) POSTINSTALL: هسته‌ها داخلِ exe هستند؛ دانلودی لازم نیست.
; ۲) PREUNINSTALL: فقط پروسه‌های *همین نصب* بسته می‌شوند.
; ۳) POSTUNINSTALL: اگر پراکسیِ ویندوز روی پورتِ محلیِ ما گیر کرده بود، وضعیتِ قبلی
;    برگردانده می‌شود؛ بعد داده‌ها پاک می‌شوند.

!macro NSIS_HOOK_POSTINSTALL
  ; هسته‌ها (xray / sing-box / geoip / wintun / relay) داخلِ خودِ exe هستند و در
  ; اولین اجرا در %LOCALAPPDATA%\Shabgard\binaries نوشته می‌شوند — دانلودی لازم نیست.
  DetailPrint "هسته‌ها همراهِ برنامه نصب شدند"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; ⚠️ قبلاً اینجا `taskkill /f /im xray.exe` و `/im sing-box.exe` بود که هستهٔ
  ; v2rayN / Hiddify / Nekorayِ کاربر را هم می‌کشت؛ پراکسیِ سیستم روی ۱۰۸۰۸ می‌ماند
  ; ولی هسته‌اش مرده بود → کلِ اینترنتِ سیستم قطع می‌شد و کاربر فکر می‌کرد
  ; «باید اپ را پاک کنم». حالا فقط پروسه‌هایی که از همین پوشه اجرا شده‌اند بسته می‌شوند.
  nsExec::Exec 'taskkill /f /im shabgard.exe'
  ; هسته‌های توکار در %LOCALAPPDATA%\Shabgard\binaries اجرا می‌شوند، نه در $INSTDIR —
  ; پس هر دو مسیر باید پوشش داده شود، وگرنه موقعِ حذف ممکن است هسته بالا بماند.
  nsExec::Exec "powershell -NoProfile -ExecutionPolicy Bypass -Command $\"Get-Process xray,sing-box,relay -ErrorAction SilentlyContinue | Where-Object { $$_.Path -like '$INSTDIR*' -or $$_.Path -like '$LOCALAPPDATA\Shabgard*' } | Stop-Process -Force$\""
  Sleep 800
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Shabgard"
  ; پراکسیِ ویندوز را قبل از پاک‌کردنِ داده‌ها سالم کن
  FileOpen $0 "$TEMP\shabgard_uninstall_proxy.ps1" w
  FileWrite $0 "$$k='HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings'$\r$\n"
  FileWrite $0 "$$p=Join-Path $$env:LOCALAPPDATA 'Shabgard\prev-proxy.json'$\r$\n"
  FileWrite $0 "$$done=$$false$\r$\n"
  FileWrite $0 "if (Test-Path $$p) { try { $$j = Get-Content $$p -Raw | ConvertFrom-Json; if ($$j.server) { Set-ItemProperty $$k -Name ProxyServer -Value $$j.server; if ([string]$$($$j.enable) -match '0x1' -or [string]$$($$j.enable) -eq '1' -or $$j.enable -eq $$true) { Set-ItemProperty $$k -Name ProxyEnable -Value 1 }; $$done=$$true } } catch {} }$\r$\n"
  FileWrite $0 "if (-not $$done) { $$s=(Get-ItemProperty $$k -Name ProxyServer -ErrorAction SilentlyContinue).ProxyServer; if ($$s -like '127.0.0.1:*') { $$port=[int](($$s -split ':')[1]); $$up=$$false; try { $$c=New-Object Net.Sockets.TcpClient; $$up=$$c.ConnectAsync('127.0.0.1',$$port).Wait(400); $$c.Close() } catch {}; if (-not $$up) { Set-ItemProperty $$k -Name ProxyEnable -Value 0 } } }$\r$\n"
  FileClose $0
  nsExec::Exec 'powershell -NoProfile -ExecutionPolicy Bypass -File "$TEMP\shabgard_uninstall_proxy.ps1"'
  Delete "$TEMP\shabgard_uninstall_proxy.ps1"
  ; فقط هسته‌های همراه (binaries) پاک می‌شوند. داده‌های کاربر (رلهٔ ذخیره‌شده،
  ; پراکسیِ قبلی، نتایجِ تست، وضعیتِ VPeeN/WARP) باید بمانند — قبلاً کلِ پوشه
  ; پاک می‌شد و هر آپدیت همهٔ ذخیره‌ها را از بین می‌برد.
  RMDir /r "$LOCALAPPDATA\Shabgard\binaries"
!macroend
