import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const skipDirs = new Set(['.git', 'node_modules', 'target', 'dist', 'Shabgard-Portable']);
const failures = [];
const files = [];

function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (!skipDirs.has(entry.name)) walk(path.join(dir, entry.name));
    } else {
      files.push(path.join(dir, entry.name));
    }
  }
}

function runNodeCheck(label, args, input) {
  const result = spawnSync(process.execPath, args, {
    cwd: root,
    input,
    encoding: 'utf8',
    windowsHide: true,
  });
  if (result.status !== 0) {
    failures.push(`${label}:\n${result.stderr || result.stdout || `exit ${result.status}`}`);
  } else {
    console.log(`OK  ${label}`);
  }
}

walk(root);
const relative = (file) => path.relative(root, file).replaceAll(path.sep, '/');

for (const file of files.filter((f) => f.endsWith('.json'))) {
  try {
    JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch (error) {
    failures.push(`${relative(file)}: invalid JSON: ${error.message}`);
  }
}
console.log(`OK  JSON parse (${files.filter((f) => f.endsWith('.json')).length} files)`);

const jsFiles = files.filter((file) =>
  (file.endsWith('.js') || file.endsWith('.mjs')) && !relative(file).endsWith('ui/relay/worker.js')
);
for (const file of jsFiles) {
  const rel = relative(file);
  runNodeCheck(rel, ['--check', rel]);
}
runNodeCheck('ui/relay/worker.js (ES module)', ['--check', '--input-type=module'], fs.readFileSync(path.join(root, 'ui/relay/worker.js'), 'utf8'));
runNodeCheck('ui/relay/Code.gs', ['--check'], fs.readFileSync(path.join(root, 'ui/relay/Code.gs'), 'utf8'));

// Check Rust include! paths so a clean source archive cannot silently depend on
// binaries or files that were present only on the maintainer's machine.
const rustRoot = path.join(root, 'src-tauri', 'src');
const rustFiles = files.filter((f) => f.endsWith('.rs'));
for (const file of rustFiles) {
  const source = fs.readFileSync(file, 'utf8');
  const re = /include_(?:bytes|str)!\s*\(\s*"([^"]+)"\s*\)/g;
  let match;
  while ((match = re.exec(source))) {
    const target = path.resolve(path.dirname(file), match[1]);
    if (!fs.existsSync(target)) failures.push(`${relative(file)}: missing include! target ${match[1]}`);
  }
}
console.log(`OK  Rust include! targets (${rustFiles.length} Rust files scanned)`);

// Ensure pinned runtime-core digests are full SHA-256 values.
const engine = fs.readFileSync(path.join(rustRoot, 'engine.rs'), 'utf8');
const mainSource = fs.readFileSync(path.join(root, 'src-tauri', 'src', 'main.rs'), 'utf8');
for (const name of ['XRAY_ZIP_SHA256', 'SINGBOX_ZIP_SHA256', 'WINTUN_ZIP_SHA256']) {
  const match = engine.match(new RegExp(`const\\s+${name}:\\s*&str\\s*=\\s*"([0-9a-fA-F]+)"`));
  if (!match || match[1].length !== 64) failures.push(`engine.rs: ${name} is missing or is not a 64-character SHA-256 pin`);
}
console.log('OK  pinned SHA-256 declarations');

// Relay credentials must not be written to persistent localStorage. The UI
// keeps a session copy in sessionStorage, saves a durable copy in the app data
// folder through the Rust commands, and removes legacy localStorage copies.
const uiApp = fs.readFileSync(path.join(root, 'ui', 'app.js'), 'utf8');
if (uiApp.includes('localStorage.setItem("relayCfg"')) {
  failures.push('ui/app.js: relay auth key must not be persisted in localStorage');
}
if (!uiApp.includes('sessionStorage.setItem("relayCfg"') || !uiApp.includes('localStorage.removeItem("relayCfg")')) {
  failures.push('ui/app.js: relay session storage / legacy copy cleanup is missing');
}
if (!uiApp.includes('save_relay_settings') || !uiApp.includes('load_relay_settings')) {
  failures.push('ui/app.js: durable relay settings save/load calls are missing');
}
if (!engine.includes('relay-saved.json')) {
  failures.push('engine.rs: durable relay settings file is missing');
}
if (!mainSource.includes('save_relay_settings') || !mainSource.includes('load_relay_settings')) {
  failures.push('main.rs: relay settings commands are not registered');
}
console.log('OK  relay credential persistence policy');

// The Windows bundle signer and signtool must not be resolved from PATH.
const tauriConfig = JSON.parse(fs.readFileSync(path.join(root, 'src-tauri', 'tauri.conf.json'), 'utf8'));
if (tauriConfig.bundle?.windows?.signCommand?.cmd !== 'C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe') {
  failures.push('tauri.conf.json: Windows signing must use the absolute System32 PowerShell path');
}
const signScript = fs.readFileSync(path.join(root, 'src-tauri', 'sign-windows.ps1'), 'utf8');
if (/Get-Command\s+signtool/i.test(signScript)) {
  failures.push('sign-windows.ps1: signtool must not be resolved through PATH');
}
console.log('OK  build-signing tool paths');

// Release CI must bundle the three verified runtime dependencies in Tauri's
// resource directory, which the Rust resolver searches as resource_dir/binaries.
if (!Array.isArray(tauriConfig.bundle?.resources) || !tauriConfig.bundle.resources.includes('binaries/')) {
  failures.push('tauri.conf.json: the binaries/ directory must be bundled as a Tauri resource');
}
const workflow = fs.readFileSync(path.join(root, '.github', 'workflows', 'windows-ci.yml'), 'utf8');
for (const name of ['xray.exe', 'sing-box.exe', 'wintun.dll']) {
  if (!workflow.includes(name)) failures.push(`windows-ci.yml: ${name} must be downloaded and validated before bundling`);
}
if (!workflow.includes('Wintun archive hash mismatch')) failures.push('windows-ci.yml: Wintun must be checked against its pinned SHA-256');
console.log('OK  release runtime resource bundling');

// Large subscriptions need a longer bounded read and a strict per-feed cap;
// fetching every mirror concurrently would multiply peak memory use.
if (!engine.includes('MAX_SUBSCRIPTION_BYTES: u64 = 32 * 1024 * 1024') ||
    !engine.includes('timeout_connect(Duration::from_secs(8))') ||
    !engine.includes('timeout_read(Duration::from_secs(15))') ||
    !engine.includes('fetch_deadline = Instant::now() + Duration::from_secs(120)') ||
    !engine.includes('for _ in 0..4.min(all.len())')) {
  failures.push('engine.rs: subscription fetch must use the 32 MiB per-feed cap, 8s connect timeout, 15s read timeout, 120-second total deadline, and four-worker bounded concurrency');
}
console.log('OK  subscription fetch bounds and timeouts');
const changelog = fs.readFileSync(path.join(root, 'CHANGELOG.md'), 'utf8');
if (!changelog.includes('shared 120-second fetch deadline') || !changelog.includes('concurrent feed downloads to four') || !changelog.includes('128 MiB aggregate cap')) {
  failures.push('CHANGELOG.md: subscription limits must match the implementation (32 MiB per feed, 128 MiB aggregate, 120-second deadline, four workers)');
}
console.log('OK  subscription changelog matches implementation');

// Stop Test All must cancel only the test worker, never the active VPN session.
const testButtonStart = uiApp.indexOf('$("#btnTest").onclick');
const testButtonEnd = uiApp.indexOf('// ---------- کنترلِ برنامه‌ها', testButtonStart);
const testButtonSource = testButtonStart >= 0 && testButtonEnd > testButtonStart ? uiApp.slice(testButtonStart, testButtonEnd) : '';
if (!testButtonSource.includes('call("cancel_test")') || testButtonSource.includes('call("cancel_connect")')) {
  failures.push('ui/app.js: Stop Test must use cancel_test and must not call cancel_connect');
}
if (!mainSource.includes('fn cancel_test()') || !mainSource.includes('fn cancel_core_install()') ||
    !mainSource.includes('engine::install_cores_with_progress')) {
  failures.push('main.rs: independent test/core-download cancellation and progress commands are required');
}
if (!uiApp.includes('S.installingCores') || !uiApp.includes('call("cancel_core_install")') ||
    !uiApp.includes('core_install_progress')) {
  failures.push('ui/app.js: core installation must expose progress and a cancellation action');
}
console.log('OK  independent core/test cancellation and progress');


// VPeeN's system-proxy mode must prove a non-trivial transfer before changing
// the Windows proxy; a tiny 204 response alone can hide carrier black-holing.
const vpeenStart = engine.indexOf('pub fn connect_vpeen(');
const vpeenEnd = engine.indexOf('fn http_probe_ms(', vpeenStart);
const vpeenConnect = vpeenStart >= 0 && vpeenEnd > vpeenStart
  ? engine.slice(vpeenStart, vpeenEnd)
  : '';
if (!vpeenConnect.includes('probe_volume(Some(port))')) {
  failures.push('engine.rs: VPeeN proxy mode must require a 64 KiB volume probe before committing the system proxy');
}

// UWP loopback changes must be reversible, checkpoint every candidate before
// mutation, and pass the package-family name as one native argument. This is
// particularly important because CheckNetIsolation parses dotted PFNs.
const uwpStart = engine.indexOf('const UWP_PS:');
const uwpRestoreStart = engine.indexOf('const UWP_RESTORE_PS:', uwpStart);
const uwpEnd = engine.indexOf('fn run_uwp_admin_script', uwpRestoreStart);
const uwpSource = uwpStart >= 0 && uwpEnd > uwpStart ? engine.slice(uwpStart, uwpEnd) : '';
if (!uwpSource.includes("$arg = '-n=' + $name") || !uwpSource.includes('Save-State @($tracked) @($name)')) {
  failures.push('engine.rs: UWP loopback changes must pass PFNs as a single native argument and checkpoint before changing Windows');
}
if (!uwpSource.includes('List Loopback Exempted AppContainers')) {
  failures.push('engine.rs: UWP loopback restore must recognize the documented empty-list output');
}
if (!engine.includes('pub fn uwp_exempt_restore()')) {
  failures.push('engine.rs: UWP loopback restore command is missing');
}
if (!uwpSource.includes('[string]$CheckPath') || !engine.includes('-CheckPath \\"{}\\\"')) {
  failures.push('engine.rs: UWP scripts must receive the absolute system CheckNetIsolation path');
}
if (engine.includes('Command::new("powershell")') || engine.includes('Command::new("powershell.exe")') ||
    engine.includes('Command::new("reg")') || engine.includes('Command::new("ipconfig")') ||
    mainSource.includes('Command::new("powershell")') || !engine.includes('GetSystemDirectoryW') ||
    !mainSource.includes('engine::system_powershell_path()')) {
  failures.push('Windows system tools must be launched from the absolute OS system directory, not PATH');
}
const gameBoostSource = engine.slice(engine.indexOf('const GAMEBOOST_PS:'), engine.indexOf('// ──', engine.indexOf('const GAMEBOOST_PS:')));
if (!gameBoostSource.includes('[string]$RegPath') || gameBoostSource.includes('& reg.exe') ||
    !gameBoostSource.includes('& $RegPath add') || !gameBoostSource.includes('& $RegPath query') ||
    !gameBoostSource.includes('& $RegPath delete') ||
    !engine.includes('-RegPath') || !engine.includes('system32_exe("reg.exe").to_string_lossy()')) {
  failures.push('Game Boost PowerShell must invoke an absolute System32 reg.exe path instead of resolving reg.exe through PATH');
}
if (!uiApp.includes('let projectedChars = 0') || !uiApp.includes('projectedChars -= k.length + oldValue.length')) {
  failures.push('backup import size preflight must calculate the projected merged size without double-counting replaced keys');
}
if (!engine.includes('p.quic = None') || !engine.includes('a.push("udp_dns_only")') || !uiApp.includes('adv_udp_dns_only:')) {
  failures.push('network analysis must not infer QUIC/Hysteria support from a DNS response on UDP/53 alone');
}
if (!engine.includes('dns_ip_answer_is_private_or_reserved') || !engine.includes('record_name == question_name') || !engine.includes('OsRng.try_fill_bytes(&mut id)')) {
  failures.push('engine.rs: DNS response analysis must check answer ownership and private/reserved IPv4 + IPv6 ranges');
}
if (uiApp.includes('p.dns_poison') || uiApp.includes('p.sni_block')) {
  failures.push('ui/app.js: network analysis still references removed overconfident DNS/SNI fields');
}

// Uninstall must retain the data directory when loopback exemptions are still
// tracked by Shabgard; otherwise Windows keeps the exemptions but loses rollback data.
const nsisHooks = fs.readFileSync(path.join(root, 'src-tauri', 'installer-hooks.nsh'), 'utf8');
if (!nsisHooks.includes("'uwp-added-exemptions.json'") || !nsisHooks.includes('$$hasUwp')) {
  failures.push('installer-hooks.nsh: uninstall must retain UWP loopback recovery state');
}
if (!nsisHooks.includes('Get-CimInstance -ClassName Win32_Process -ErrorAction Stop') ||
    !nsisHooks.includes(String.raw`shabgard_(boost|tun)_(\d+)\.ps1`) ||
    !nsisHooks.includes('AddSeconds(25)') || !nsisHooks.includes('Abort') ||
    !nsisHooks.includes('$$ErrorActionPreference=\'Stop\'') ||
    !nsisHooks.includes('\"$SYSDIR\\taskkill.exe\"') ||
    !nsisHooks.includes('$$waitFlags=@()') || nsisHooks.includes("nsExec::Exec 'taskkill ")) {
  failures.push('installer-hooks.nsh: uninstall must identify active wrappers, wait for their cleanup, abort safely on timeout, and use the absolute System32 taskkill path');
}
if (!engine.includes('if($addedNames.Count -eq 0 -and $pendingNames.Count -eq 0)')) {
  failures.push('engine.rs: UWP helper must not leave an empty recovery marker');
}
if (!engine.includes('if wait != 0 {') || !engine.includes('let already_exited = WaitForSingleObject(h as *mut _, 0) == 0;')) {
  failures.push('engine.rs: UWP timeout/wait failure must not delete temp files while elevated worker may still be running');
}
// Backup files are scoped to UI settings; do not overstate coverage or export relay secrets.
if (!uiApp.includes('schema: 1') || !uiApp.includes('parsed.values') || !uiApp.includes('k === "relayCfg"')) {
  failures.push('ui/app.js: versioned UI-only backup validation / relay secret exclusion is missing');
}
if (!engine.includes('UPDATE_CERT_SHA256') || !engine.includes('ComputeHash($s.SignerCertificate.RawData)') ||
    !engine.includes('SHABGARD_UPDATE_CERT_SHA256') || engine.includes('UPDATE_PUBLISHER')) {
  failures.push('updater must pin the signer certificate DER SHA-256 fingerprint, not its non-unique Subject string');
}
if (!fs.readFileSync(path.join(root, 'src-tauri', 'build.rs'), 'utf8').includes('SHABGARD_UPDATE_CERT_SHA256')) {
  failures.push('build.rs must rerun when the updater certificate fingerprint environment variable changes');
}
if (uiApp.includes('Save all settings, subs, configs and app rules')) {
  failures.push('ui/app.js: backup description still claims to include runtime VPN configs');
}
if (!uiApp.includes('Backward compatibility with pre-schema Shabgard backups') || !uiApp.includes('window.confirm(warning)')) {
  failures.push('ui/app.js: legacy backup import or explicit UWP security confirmation is missing');
}

// The one-click Windows build helper must stay aligned with the runtime-core
// pins in Rust. It must verify each upstream archive before bundling it.
const buildBatPath = path.join(root, 'build.bat');
const runtimeHelperPath = path.join(root, 'scripts', 'prepare-runtime.ps1');
const nsisHelperPath = path.join(root, 'scripts', 'prepare-nsis.ps1');
if (!fs.existsSync(buildBatPath) || !fs.existsSync(runtimeHelperPath) || !fs.existsSync(nsisHelperPath)) {
  failures.push('Windows build helper files (build.bat / scripts/prepare-runtime.ps1 / scripts/prepare-nsis.ps1) are missing');
} else {
  const buildBat = fs.readFileSync(buildBatPath, 'utf8');
  const runtimeHelper = fs.readFileSync(runtimeHelperPath, 'utf8');
  const nsisHelper = fs.readFileSync(nsisHelperPath, 'utf8');
  for (const step of ['npm ci', 'npm run check', 'cargo test --manifest-path src-tauri\\Cargo.toml --locked', 'npm run tauri -- build']) {
    if (!buildBat.includes(step)) failures.push(`build.bat is missing required build step: ${step}`);
  }
  if (!runtimeHelper.includes('Get-FileHash') || !runtimeHelper.includes('Expand-Archive') ||
      !runtimeHelper.includes('SHA-256 mismatch')) {
    failures.push('prepare-runtime.ps1 must verify archive SHA-256 before extracting runtime binaries');
  }
  const nsisHash = 'ba63dffc4410ee89193e1cb5a41989991bd77c61068da17e3156d136b7b0b3d8';
  if (!buildBat.includes('prepare-nsis.ps1') || !nsisHelper.includes('Get-FileHash') ||
      !nsisHelper.includes('Expand-Archive') || !nsisHelper.toLowerCase().includes(nsisHash)) {
    failures.push('build.bat must prepare portable NSIS 3.13 and verify its pinned SHA-256 before use');
  }
  for (const name of ['XRAY_ZIP_SHA256', 'SINGBOX_ZIP_SHA256', 'WINTUN_ZIP_SHA256']) {
    const pin = engine.match(new RegExp(`const\\s+${name}:\\s*&str\\s*=\\s*"([0-9a-fA-F]+)"`));
    if (!pin || !runtimeHelper.includes(pin[1])) {
      failures.push(`prepare-runtime.ps1 archive hash for ${name} must match engine.rs`);
    }
  }
}

if (failures.length) {
  console.error(`\n${failures.length} source check(s) failed:`);
  for (const failure of failures) console.error(`\n${failure}`);
  process.exitCode = 1;
} else {
  console.log('\nAll static source checks passed. This does not compile Rust or execute Windows/network integration tests.');
}
