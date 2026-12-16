# Windows installation and release packaging

StrudelOffice uses native Rust desktop binaries. The release packaging scripts create per-user Windows packages without requiring administrator rights.

## Build and package

From a PowerShell terminal in the repository root:

```powershell
.\scripts\package-windows.ps1 -App all
```

The script builds the workspace in release mode and writes the combined package to `dist\windows\StrudelOffice-windows-x64.zip`. You can create one application package with `-App text`, `-App sheets` or `-App slides`.

If the release binaries already exist, pass `-SkipBuild` to avoid rebuilding:

```powershell
.\scripts\package-windows.ps1 -App all -SkipBuild
```

Each archive includes the application executable(s), install and uninstall scripts, and a short installation guide. A SHA-256 checksum is written beside each ZIP.

## Install

Extract the ZIP, open PowerShell in the extracted directory and run:

```powershell
.\install-windows.ps1 -App all -DesktopShortcut
```

The installer copies the selected applications into the current user's local Programs directory, creates Start Menu shortcuts, optionally creates desktop shortcuts and registers each application in Windows Settings > Apps. It does not need administrator rights.

For one app, replace `all` with `text`, `sheets` or `slides`.

## Uninstall

Use Windows Settings > Apps > Installed apps, or run the included uninstaller:

```powershell
.\uninstall-windows.ps1 -App text
```

The uninstaller removes application binaries, shortcuts and uninstall registration. It deliberately does not remove user documents, settings, recent-file history or recovery data.

## Application artwork

The original individual application logos were supplied separately by the project owner but are not currently present in this repository branch. The installer will use the exact original `.ico` files if they are placed in `assets/apps` with these names:

- `strudeltext.ico`
- `strudelsheets.ico`
- `strudelslides.ico`

No substitute, traced or reconstructed artwork is generated. Until the original icon files are added, Windows shortcuts use the executable's embedded/default icon. This is a known packaging limitation, not a claim that branded icons are complete.

## Verification

The packaging scripts are committed but have not yet been executed on a Windows machine. A successful package still depends on a successful `cargo build --workspace --release` and the Windows native build prerequisites documented in [platform notes](PLATTFORMEN.md).
