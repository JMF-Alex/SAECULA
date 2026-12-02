# Dev build: console, F3 debug overlay, click logging. Run from anywhere; extra args go to the game.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
cargo run -p saecula --features dev -- @args
exit $LASTEXITCODE
