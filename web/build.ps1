$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
cargo rustc --lib --target wasm32-unknown-unknown --profile wasm-release --locked --crate-type cdylib -- -C link-arg=-zstack-size=8388608
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
wasm-bindgen target/wasm32-unknown-unknown/wasm-release/armory_schema_tracker.wasm `
  --out-dir web/wasm --target web --no-typescript `
  --remove-name-section --remove-producers-section
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$wasmOpt = $env:WASM_OPT
if (-not $wasmOpt) {
  $cmd = Get-Command wasm-opt -ErrorAction SilentlyContinue
  if (-not $cmd) {
    Write-Error 'wasm-opt not found; install Binaryen or set WASM_OPT to the wasm-opt binary'
    exit 1
  }
  $wasmOpt = $cmd.Source
}
$wasm = 'web/wasm/armory_schema_tracker_bg.wasm'
$wasmOptArgs = @(
  '-Oz',
  '--enable-mutable-globals',
  '--enable-nontrapping-float-to-int',
  '--enable-bulk-memory',
  '--enable-sign-ext',
  '--enable-reference-types',
  '--enable-multivalue',
  '--enable-bulk-memory-opt',
  '--enable-call-indirect-overlong',
  '--strip-debug',
  '--strip-producers',
  $wasm,
  '-o',
  "$wasm.opt"
)
& $wasmOpt @wasmOptArgs
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Move-Item -Force "$wasm.opt" $wasm
$shellFiles = @(
  'web/wasm/armory_schema_tracker_bg.wasm',
  'web/wasm/armory_schema_tracker.js',
  'web/index.html',
  'web/main.js',
  'web/manifest.webmanifest',
  'web/favicon.svg',
  'web/favicon.ico',
  'web/favicon.png',
  'web/icon-192.png',
  'web/icon-512.png',
  'web/icon-maskable-512.png',
  'web/apple-touch-icon.png'
)
$joinedHashes = ($shellFiles | ForEach-Object {
  if (-not (Test-Path $_)) {
    Write-Error "missing web shell file: $_"
    exit 1
  }
  (Get-FileHash $_ -Algorithm SHA256).Hash
}) -join ''
$version = [Convert]::ToHexString(
  [System.Security.Cryptography.SHA256]::HashData([Text.Encoding]::ASCII.GetBytes($joinedHashes))
).ToLower().Substring(0, 16)
$template = Get-Content 'web/sw.template.js' -Raw
[System.IO.File]::WriteAllText(
  (Join-Path $root 'web/sw.js'),
  $template.Replace('__BUILD_VERSION__', $version),
  [System.Text.UTF8Encoding]::new($false)
)
Write-Host "Built web/wasm and web/sw.js (version $version). Serve with: python -m http.server 8080 --bind 127.0.0.1 --directory web"
