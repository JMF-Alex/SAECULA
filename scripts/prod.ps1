# Prod build: optimised, no console window, logs to saecula.log. Packages into dist/saecula/.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
cargo build --release -p saecula
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$out = "dist/saecula"
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item target/release/saecula.exe, saecula.toml $out -Force
Write-Host "Packaged to $out. Run $out/saecula.exe"
