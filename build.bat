@echo off
setlocal DisableDelayedExpansion
chcp 65001 >nul
cd /d "%~dp0"

echo ============================================================
echo  SHABGARD 1.44.2 - Windows x64 build
echo ============================================================
echo.

echo [1/7] Checking required tools...
where node.exe >nul 2>&1
if errorlevel 1 goto :missing_node
where npm.cmd >nul 2>&1
if errorlevel 1 goto :missing_npm
where rustc.exe >nul 2>&1
if errorlevel 1 goto :missing_rust
where cargo.exe >nul 2>&1
if errorlevel 1 goto :missing_cargo
where rustup.exe >nul 2>&1
if errorlevel 1 goto :missing_rustup

for /f "tokens=1 delims=." %%V in ('node -p "process.versions.node.split('.')[0]" 2^>nul') do set "NODE_MAJOR=%%V"
if not defined NODE_MAJOR goto :bad_node
if %NODE_MAJOR% LSS 18 goto :old_node

for /f "tokens=2 delims=:" %%H in ('rustc -vV ^| findstr /b /c:"host:"') do set "RUST_HOST=%%H"
set "RUST_HOST=%RUST_HOST: =%"
if /i not "%RUST_HOST%"=="x86_64-pc-windows-msvc" goto :wrong_rust

rem Load the Visual Studio C++ x64 environment if this is not already a VS Developer Prompt.
where cl.exe >nul 2>&1
if errorlevel 1 call :load_vs
where cl.exe >nul 2>&1
if errorlevel 1 goto :missing_msvc
where link.exe >nul 2>&1
if errorlevel 1 goto :missing_link
where rc.exe >nul 2>&1
if errorlevel 1 goto :missing_sdk

rem Tauri's configured installer target is NSIS. Prefer a system install,
rem but automatically fetch a portable, SHA-256-pinned copy into .tools when
rem NSIS is missing. This does not require administrator rights.
if not defined NSISDIR if exist "%ProgramFiles(x86)%\NSIS\Include\MakeNSIS.nsh" set "NSISDIR=%ProgramFiles(x86)%\NSIS"
if not defined NSISDIR if exist "%ProgramFiles%\NSIS\Include\MakeNSIS.nsh" set "NSISDIR=%ProgramFiles%\NSIS"
if not defined NSISDIR if exist "%ProgramFiles(x86)%\NSIS\makensis.exe" set "NSISDIR=%ProgramFiles(x86)%\NSIS"
if not defined NSISDIR if exist "%ProgramFiles%\NSIS\makensis.exe" set "NSISDIR=%ProgramFiles%\NSIS"
if defined NSISDIR set "PATH=%NSISDIR%;%NSISDIR%\Bin;%NSISDIR%\bin;%PATH%"
where makensis.exe >nul 2>&1
if errorlevel 1 (
  echo     NSIS was not found. Preparing portable NSIS 3.13 locally...
  if not exist "%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" goto :missing_powershell
  "%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\prepare-nsis.ps1" -Destination "%~dp0.tools\nsis-3.13"
)
if errorlevel 1 goto :failed
if not defined NSISDIR set "NSISDIR=%~dp0.tools\nsis-3.13"
set "PATH=%NSISDIR%;%NSISDIR%\Bin;%NSISDIR%\bin;%PATH%"
where makensis.exe >nul 2>&1
if errorlevel 1 goto :missing_nsis

echo     Node: 
node --version
echo     Rust:
rustc --version
echo     Cargo:
cargo --version
echo     MSVC and NSIS: found / locally prepared
echo.

echo [2/7] Ensuring the Windows MSVC Rust target exists...
rustup target list --installed | findstr /i /x "x86_64-pc-windows-msvc" >nul
if errorlevel 1 (
  rustup target add x86_64-pc-windows-msvc
  if errorlevel 1 goto :failed
)

echo.
echo [3/7] Optional: bundle verified Xray, sing-box and Wintun binaries.
echo This downloads the exact versions and SHA-256-pinned archives used by Windows CI.
echo Choose N to build without bundled cores; Shabgard can download missing cores on first use.
choice /C YN /M "Download and bundle the pinned runtime binaries"
if errorlevel 2 goto :skip_cores

set "PS_EXE=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
if not exist "%PS_EXE%" goto :missing_powershell
"%PS_EXE%" -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\prepare-runtime.ps1" -Destination "%~dp0src-tauri\binaries"
if errorlevel 1 goto :failed
set "CORES_READY=1"
goto :after_cores

:skip_cores
set "CORES_READY=0"
:after_cores

echo.
echo [4/7] Installing locked JavaScript dependencies...
call npm ci
if errorlevel 1 goto :failed

echo.
echo [5/7] Running static source checks...
call npm run check
if errorlevel 1 goto :failed

echo.
echo [6/7] Running Rust unit tests...
cargo test --manifest-path src-tauri\Cargo.toml --locked
if errorlevel 1 goto :failed

if "%CORES_READY%"=="1" (
  echo.
  echo Running integration checks against the bundled Xray and sing-box cores...
  cargo test --manifest-path src-tauri\Cargo.toml --locked generated_configs_pass_xray_test -- --ignored
  if errorlevel 1 goto :failed
  cargo test --manifest-path src-tauri\Cargo.toml --locked iran_bypass_config_passes_xray_test -- --ignored
  if errorlevel 1 goto :failed
  cargo test --manifest-path src-tauri\Cargo.toml --locked singbox_configs_pass_check -- --ignored
  if errorlevel 1 goto :failed
) else (
  echo.
  echo NOTE: Core integration tests were skipped because runtime binaries were not bundled.
)

echo.
echo [7/7] Building the Windows NSIS installer...
call npm run tauri -- build
if errorlevel 1 goto :failed

echo.
echo ============================================================
echo  BUILD SUCCEEDED
echo ============================================================
if exist "%~dp0src-tauri\target\release\bundle\nsis" (
  echo Installer output:
  echo %~dp0src-tauri\target\release\bundle\nsis
  explorer "%~dp0src-tauri\target\release\bundle\nsis" >nul 2>&1
) else (
  echo Build completed. Check src-tauri\target\release\bundle for the installer.
)
echo.
echo Note: an unsigned build is expected unless signing variables are configured.
echo Press any key to close this window...
pause >nul
exit /b 0

:load_vs
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" exit /b 0
set "VSINSTALL="
for /f "usebackq tokens=*" %%I in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%I"
if defined VSINSTALL if exist "%VSINSTALL%\Common7\Tools\VsDevCmd.bat" (
  call "%VSINSTALL%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64 >nul
)
exit /b 0

:missing_node
echo ERROR: Node.js is not installed or not on PATH. Install Node.js 18 or newer.
goto :failed
:missing_npm
echo ERROR: npm was not found. Reinstall Node.js with npm enabled.
goto :failed
:bad_node
echo ERROR: Could not determine the Node.js version.
goto :failed
:old_node
echo ERROR: Node.js 18 or newer is required.
goto :failed
:missing_rust
echo ERROR: Rust is missing. Install rustup and the stable MSVC toolchain.
goto :failed
:missing_cargo
echo ERROR: Cargo is missing. Install the Rust MSVC toolchain.
goto :failed
:missing_rustup
echo ERROR: rustup is missing; install Rust using rustup.rs.
goto :failed
:wrong_rust
echo ERROR: The active Rust host is "%RUST_HOST%". This build requires x86_64-pc-windows-msvc.
echo Install/select the stable-x86_64-pc-windows-msvc toolchain, then run this file again.
goto :failed
:missing_msvc
echo ERROR: MSVC C++ Build Tools were not found.
echo Install Visual Studio 2022 Build Tools with "Desktop development with C++" and the Windows 10/11 SDK.
goto :failed
:missing_link
echo ERROR: link.exe was not found. Repair the Visual Studio C++ Build Tools installation.
goto :failed
:missing_sdk
echo ERROR: Windows SDK resource compiler rc.exe was not found.
echo Install the Windows 10/11 SDK from Visual Studio Installer.
goto :failed
:missing_nsis
echo ERROR: makensis.exe is still unavailable after preparing portable NSIS.
echo Check scripts\prepare-nsis.ps1 output, network access to SourceForge, and the .tools\nsis-3.13 folder.
echo Manual install: winget install -e --id NSIS.NSIS
goto :failed
:missing_powershell
echo ERROR: Windows PowerShell could not be found at the standard System32 path.
goto :failed

:failed
echo.
echo ============================================================
echo  BUILD FAILED - see the error above
echo ============================================================
echo No installer was declared successful. Fix the error and run build.bat again.
echo Press any key to close this window...
pause >nul
exit /b 1
