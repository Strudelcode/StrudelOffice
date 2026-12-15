[CmdletBinding()]
param(
    [ValidateSet("text", "sheets", "slides", "all")]
    [string]$App = "text",
    [ValidateSet("debug", "release")]
    [string]$Profile = "debug",
    [switch]$BuildOnly
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

foreach ($Tool in @("cargo", "rustc")) {
    if (-not (Get-Command $Tool -ErrorAction SilentlyContinue)) {
        throw "$Tool was not found. Install Rust via https://rustup.rs/, reopen PowerShell and retry."
    }
}

$Packages = switch ($App) {
    "text" { @("strudel-text") }
    "sheets" { @("strudel-sheets") }
    "slides" { @("strudel-slides") }
    "all" { @("strudel-text", "strudel-sheets", "strudel-slides") }
}
if ($App -eq "all" -and -not $BuildOnly) { throw "Use -BuildOnly with -App all; launch one GUI application per terminal." }

Write-Host "StrudelOffice — $App ($Profile)" -ForegroundColor Cyan
Write-Host (rustc --version)
foreach ($Package in $Packages) {
    Write-Host "`n==> $Package" -ForegroundColor Green
    $CargoArgs = @("run", "-p", $Package)
    if ($Profile -eq "release") { $CargoArgs += "--release" }
    if ($BuildOnly) { $CargoArgs[0] = "build" }
    & cargo @CargoArgs
    if ($LASTEXITCODE -ne 0) { throw "Cargo failed for $Package (exit $LASTEXITCODE)." }
}
