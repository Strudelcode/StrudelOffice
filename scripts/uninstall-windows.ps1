[CmdletBinding()]
param(
    [ValidateSet("text", "sheets", "slides")]
    [string]$App,
    [string]$InstallRoot = (Join-Path $env:LOCALAPPDATA "Programs\StrudelOffice")
)
$ErrorActionPreference = "Stop"
$Apps = @{
    text   = @{ Package = "strudel-text";   Display = "StrudelText" }
    sheets = @{ Package = "strudel-sheets"; Display = "StrudelSheets" }
    slides = @{ Package = "strudel-slides"; Display = "StrudelSlides" }
}
$Item = $Apps[$App]
if (-not $Item) { throw "Unknown StrudelOffice application: $App" }
$AppDirectory = Join-Path $InstallRoot $Item.Package
$StartMenuShortcut = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\StrudelOffice\$($Item.Display).lnk"
$DesktopShortcut = Join-Path ([Environment]::GetFolderPath("Desktop")) ($Item.Display + ".lnk")
$UninstallKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\StrudelOffice-$($Item.Package)"
foreach ($Path in @($StartMenuShortcut, $DesktopShortcut)) {
    if (Test-Path -LiteralPath $Path) { Remove-Item -LiteralPath $Path -Force }
}
if (Test-Path -LiteralPath $AppDirectory) { Remove-Item -LiteralPath $AppDirectory -Recurse -Force }
if (Test-Path -LiteralPath $UninstallKey) { Remove-Item -LiteralPath $UninstallKey -Recurse -Force }
$StartMenuDirectory = Split-Path -Parent $StartMenuShortcut
if ((Test-Path -LiteralPath $StartMenuDirectory) -and
    -not (Get-ChildItem -LiteralPath $StartMenuDirectory -Force | Select-Object -First 1)) {
    Remove-Item -LiteralPath $StartMenuDirectory -Force
}
Write-Host "Uninstalled $($Item.Display). User documents and settings were not touched." -ForegroundColor Green
