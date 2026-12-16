[CmdletBinding()]
param(
    [ValidateSet("text", "sheets", "slides", "all")]
    [string]$App = "all",
    [string]$OutputDirectory = (Join-Path (Split-Path -Parent $PSScriptRoot) "dist\windows"),
    [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root
$AppMap = @{
    text   = @{ Package = "strudel-text";   Exe = "strudel-text.exe";   Icon = "strudeltext.ico" }
    sheets = @{ Package = "strudel-sheets"; Exe = "strudel-sheets.exe"; Icon = "strudelsheets.ico" }
    slides = @{ Package = "strudel-slides"; Exe = "strudel-slides.exe"; Icon = "strudelslides.ico" }
}
$Selected = if ($App -eq "all") { @("text", "sheets", "slides") } else { @($App) }
foreach ($Tool in @("cargo", "rustc")) {
    if (-not (Get-Command $Tool -ErrorAction SilentlyContinue)) {
        throw "$Tool is required. Install the stable Rust toolchain from https://rustup.rs/."
    }
}
if (-not $SkipBuild) {
    Write-Host "Building optimized StrudelOffice desktop binaries..." -ForegroundColor Cyan
    cargo build --workspace --release
    if ($LASTEXITCODE -ne 0) { throw "Release build failed with exit code $LASTEXITCODE." }
}
$Uninstaller = Join-Path $PSScriptRoot "uninstall-windows.ps1"
$Installer = Join-Path $PSScriptRoot "install-windows.ps1"
foreach ($Path in @($Uninstaller, $Installer)) {
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { throw "Packaging script dependency missing: $Path" }
    $Tokens = $null
    $ParseErrors = $null
    [System.Management.Automation.Language.Parser]::ParseFile($Path, [ref]$Tokens, [ref]$ParseErrors) | Out-Null
    if ($ParseErrors.Count -gt 0) {
        $Details = ($ParseErrors | ForEach-Object { $_.Message }) -join "; "
        throw "PowerShell syntax validation failed for $Path : $Details"
    }
}
New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
$StageNames = if ($App -eq "all") { @("StrudelOffice") } else { @($AppMap[$App].Package) }
foreach ($StageName in $StageNames) {
    $Stage = Join-Path $OutputDirectory ($StageName + "-windows-x64")
    if (Test-Path -LiteralPath $Stage) { Remove-Item -LiteralPath $Stage -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $Stage | Out-Null
    $PackageKeys = if ($App -eq "all") { @("text", "sheets", "slides") } else { @($App) }
    foreach ($Key in $PackageKeys) {
        $Item = $AppMap[$Key]
        $Binary = Join-Path $Root ("target\release\" + $Item.Exe)
        if (-not (Test-Path -LiteralPath $Binary -PathType Leaf)) {
            throw "Release binary missing: $Binary. Run without -SkipBuild."
        }
        Copy-Item -LiteralPath $Binary -Destination (Join-Path $Stage $Item.Exe) -Force
        # Exact user-supplied artwork is optional until its original file is available.
        $Icon = Join-Path $Root ("assets\apps\" + $Item.Icon)
        if (Test-Path -LiteralPath $Icon -PathType Leaf) {
            Copy-Item -LiteralPath $Icon -Destination (Join-Path $Stage $Item.Icon) -Force
        }
    }
    Copy-Item -LiteralPath $Installer -Destination (Join-Path $Stage "install-windows.ps1") -Force
    Copy-Item -LiteralPath $Uninstaller -Destination (Join-Path $Stage "uninstall-windows.ps1") -Force
    $InstallTarget = if ($App -eq "all") { "all" } else { $App }
    @"
StrudelOffice — Windows x64 release package
============================================
Applications: $($PackageKeys -join ", ")
Build profile: release
Runtime: native Rust desktop application

Install:
  Run install-windows.ps1 with PowerShell:
  powershell -NoProfile -ExecutionPolicy Bypass -File .\install-windows.ps1 -App $InstallTarget -DesktopShortcut

Uninstall:
  Use Windows Settings > Apps, or run uninstall-windows.ps1 with -App text, sheets or slides.

Documents, settings and recovery data remain in the user's profile.
No cloud account or network connection is required for normal application use.
"@ | Set-Content -LiteralPath (Join-Path $Stage "README-INSTALL.txt") -Encoding UTF8
    $Archive = Join-Path $OutputDirectory ($StageName + "-windows-x64.zip")
    if (Test-Path -LiteralPath $Archive) { Remove-Item -LiteralPath $Archive -Force }
    Compress-Archive -Path (Join-Path $Stage "*") -DestinationPath $Archive -CompressionLevel Optimal
    $Hash = (Get-FileHash -LiteralPath $Archive -Algorithm SHA256).Hash
    Set-Content -LiteralPath ($Archive + ".sha256") -Value "$Hash  $(Split-Path -Leaf $Archive)" -Encoding ASCII
    Write-Host "Created $Archive" -ForegroundColor Green
}
Write-Host "Windows release packaging completed." -ForegroundColor Cyan
