[CmdletBinding()]
param([switch]$SkipClippy)
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root
foreach ($Tool in @("cargo", "rustc")) {
    if (-not (Get-Command $Tool -ErrorAction SilentlyContinue)) { throw "$Tool was not found. Install Rust from https://rustup.rs/." }
}
Write-Host "1/4 — Formatting" -ForegroundColor Cyan
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { throw "Formatting check failed." }
Write-Host "2/4 — Workspace compile check" -ForegroundColor Cyan
cargo check --workspace --all-targets
if ($LASTEXITCODE -ne 0) { throw "Workspace check failed." }
Write-Host "3/4 — Unit and integration tests" -ForegroundColor Cyan
cargo test --workspace
if ($LASTEXITCODE -ne 0) { throw "Workspace tests failed." }
if (-not $SkipClippy) {
    Write-Host "4/4 — Clippy" -ForegroundColor Cyan
    cargo clippy --workspace --all-targets
    if ($LASTEXITCODE -ne 0) { throw "Clippy failed." }
}
Write-Host "`nAll requested local checks completed." -ForegroundColor Green
