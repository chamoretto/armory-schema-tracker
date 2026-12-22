$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
cargo rustc --lib --target wasm32-unknown-unknown --profile wasm-release --locked -- -C link-arg=-zstack-size=8388608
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
Write-Host 'Built web/wasm. Serve with: python -m http.server 8080 --bind 127.0.0.1 --directory web'
