[CmdletBinding()]
param(
    [ValidateSet("text", "sheets", "slides", "all")]
    [string]$App = "all",
    [string]$PackageRoot = $PSScriptRoot,
    [string]$InstallRoot = (Join-Path $env:LOCALAPPDATA "Programs\StrudelOffice"),
    [switch]$DesktopShortcut
)
$ErrorActionPreference = "Stop"
$Apps = @{
    text   = @{ Package = "strudel-text";   Display = "StrudelText";   Exe = "strudel-text.exe";   Icon = "strudeltext.ico" }
    sheets = @{ Package = "strudel-sheets"; Display = "StrudelSheets"; Exe = "strudel-sheets.exe"; Icon = "strudelsheets.ico" }
    slides = @{ Package = "strudel-slides"; Display = "StrudelSlides"; Exe = "strudel-slides.exe"; Icon = "strudelslides.ico" }
}
$Selected = if ($App -eq "all") { @("text", "sheets", "slides") } else { @($App) }
$Shell = New-Object -ComObject WScript.Shell
$StartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\StrudelOffice"
$UninstallerSource = Join-Path $PackageRoot "uninstall-windows.ps1"
if (-not (Test-Path -LiteralPath $PackageRoot -PathType Container)) { throw "Package directory does not exist: $PackageRoot" }
if (-not (Test-Path -LiteralPath $UninstallerSource -PathType Leaf)) { throw "Package is incomplete: uninstall-windows.ps1 is missing." }
# Validate every requested binary before changing the current installation.
foreach ($Key in $Selected) {
    $SourceExe = Join-Path $PackageRoot $Apps[$Key].Exe
    if (-not (Test-Path -LiteralPath $SourceExe -PathType Leaf)) {
        throw "Missing executable: $SourceExe. No files have been installed or replaced."
    }
}
New-Item -ItemType Directory -Force -Path $InstallRoot, $StartMenu | Out-Null
foreach ($Key in $Selected) {
    $Item = $Apps[$Key]
    $SourceExe = Join-Path $PackageRoot $Item.Exe
    $AppDirectory = Join-Path $InstallRoot $Item.Package
    New-Item -ItemType Directory -Force -Path $AppDirectory | Out-Null
    $DestinationExe = Join-Path $AppDirectory $Item.Exe
    Copy-Item -LiteralPath $SourceExe -Destination $DestinationExe -Force
    Copy-Item -LiteralPath $UninstallerSource -Destination (Join-Path $AppDirectory "uninstall-windows.ps1") -Force
    # Only use original artwork supplied for this product. Never synthesize a replacement mark.
    $IconSource = Join-Path $PackageRoot $Item.Icon
    $IconPath = $null
    if (Test-Path -LiteralPath $IconSource -PathType Leaf) {
        $IconPath = Join-Path $AppDirectory $Item.Icon
        Copy-Item -LiteralPath $IconSource -Destination $IconPath -Force
    }
    $ShortcutPath = Join-Path $StartMenu ($Item.Display + ".lnk")
    $Shortcut = $Shell.CreateShortcut($ShortcutPath)
    $Shortcut.TargetPath = $DestinationExe
    $Shortcut.WorkingDirectory = $AppDirectory
    $Shortcut.Description = "$($Item.Display) — StrudelOffice"
    $Shortcut.IconLocation = if ($IconPath) { "$IconPath,0" } else { "$DestinationExe,0" }
    $Shortcut.Save()
    if ($DesktopShortcut) {
        $DesktopPath = Join-Path ([Environment]::GetFolderPath("Desktop")) ($Item.Display + ".lnk")
        $Desktop = $Shell.CreateShortcut($DesktopPath)
        $Desktop.TargetPath = $DestinationExe
        $Desktop.WorkingDirectory = $AppDirectory
        $Desktop.Description = "$($Item.Display) — StrudelOffice"
        $Desktop.IconLocation = if ($IconPath) { "$IconPath,0" } else { "$DestinationExe,0" }
        $Desktop.Save()
    }
    $UninstallKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\StrudelOffice-$($Item.Package)"
    New-Item -Path $UninstallKey -Force | Out-Null
    $UninstallScript = Join-Path $AppDirectory "uninstall-windows.ps1"
    $PowerShellPath = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"
    $UninstallCommand = '"' + $PowerShellPath + '" -NoProfile -ExecutionPolicy Bypass -File "' + $UninstallScript + '" -App ' + $Key + ' -InstallRoot "' + $InstallRoot + '"'
    New-ItemProperty -Path $UninstallKey -Name "DisplayName" -Value $Item.Display -PropertyType String -Force | Out-Null
    New-ItemProperty -Path $UninstallKey -Name "DisplayPublisher" -Value "Strudelcode" -PropertyType String -Force | Out-Null
    New-ItemProperty -Path $UninstallKey -Name "DisplayVersion" -Value "0.1.0" -PropertyType String -Force | Out-Null
    New-ItemProperty -Path $UninstallKey -Name "InstallLocation" -Value $AppDirectory -PropertyType String -Force | Out-Null
    New-ItemProperty -Path $UninstallKey -Name "DisplayIcon" -Value $(if ($IconPath) { $IconPath } else { $DestinationExe }) -PropertyType String -Force | Out-Null
    New-ItemProperty -Path $UninstallKey -Name "UninstallString" -Value $UninstallCommand -PropertyType String -Force | Out-Null
    New-ItemProperty -Path $UninstallKey -Name "NoModify" -Value 1 -PropertyType DWord -Force | Out-Null
    New-ItemProperty -Path $UninstallKey -Name "NoRepair" -Value 1 -PropertyType DWord -Force | Out-Null
    Write-Host "Installed $($Item.Display) to $AppDirectory" -ForegroundColor Green
}
Write-Host "StrudelOffice installation completed for the current Windows user." -ForegroundColor Cyan
