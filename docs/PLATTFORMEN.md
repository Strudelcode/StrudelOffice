# Plattformunterstützung und Builds

## Ziel

StrudelOffice wird als native Rust-Desktopsoftware für alle drei Desktopplattformen entwickelt:

- Windows 10/11 (x86-64)
- macOS (Architektur des nativen GitHub-Runners; Apple Silicon und Intel werden gesondert geprüft)
- Linux (x86-64, zunächst Ubuntu/Debian-basierte Systeme; weitere Distributionen folgen)

Die Anwendungen verwenden keine Browseroberfläche und benötigen für die Kernfunktionen keine Netzwerkverbindung.

## Status und Verbindlichkeit

| Plattform | CI-Formatierung / Check / Tests / Clippy | Release-Build | Installer |
|---|---|---|---|
| Windows x86-64 | Manuell auslösbar | Automatisierter Portable-Build | Per-user ZIP-Installer-Skripte vorhanden; noch nicht auf Windows verifiziert |
| macOS native runner | Manuell auslösbar | Automatisierter Portable-Build | Noch offen |
| Linux x86-64 | Manuell auslösbar | Automatisierter Portable-Build | Noch offen |

Ein erfolgreicher CI-Build ist ein notwendiger technischer Nachweis, aber noch keine vollständige Freigabe. GUI-Start, Dateidialoge, Tastatur, Clipboard, Dateiersetzung, Druck und HiDPI müssen zusätzlich auf echten Geräten getestet werden.

## Voraussetzungen für Entwicklung

### Alle Plattformen

- Aktuelles stabiles Rust-Toolchain mit Cargo
- Git
- Ein nativer C/C++-Linker und die Build-Werkzeuge des Betriebssystems (nur als Toolchain-Abhängigkeit; Produktlogik bleibt Rust)

### Linux

Auf Debian/Ubuntu werden für die eframe/Glow-, X11- und Wayland-Builds diese Systempakete verwendet:

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libx11-dev libxkbcommon-x11-0 \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libegl1-mesa-dev libgl1-mesa-dev
```

Andere Distributionen benötigen die entsprechenden Pakete ihrer Paketverwaltung. Die konkreten Abhängigkeiten können sich mit dem UI-Backend ändern.

### Windows

- Rust MSVC Toolchain
- Visual Studio Build Tools mit C++-Buildtools und Windows SDK

### macOS

- Xcode Command Line Tools
- Rust-Zielplattform für die jeweilige Architektur

## Lokaler Build

Im Repository-Root:

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
```

Einzelne Apps:

```bash
cargo run -p strudel-text
cargo run -p strudel-sheets
cargo run -p strudel-slides
```

## CI und Artefakte

- `.github/workflows/ci.yml` führt Formatierung, Check, Tests und Clippy auf Windows, macOS und Linux aus.
- `.github/workflows/build-desktop.yml` baut die drei App-Binaries auf den jeweiligen nativen Runnern bei Branch-Pushes, Tags und manuellem Start und stellt sie als GitHub Actions Artefakte bereit.
- Die Artefakte sind zunächst portable Entwicklungs-Builds, keine signierten Installer oder Store-Pakete.

## Noch erforderliche Plattformarbeit

1. GUI-Start- und Smoke-Tests auf echten Windows-, macOS- und Linux-Desktops.
2. Native Dateidialoge, Drag-and-drop, Clipboard und Tastaturbelegung je Plattform testen.
3. Sichere atomare Dateiersetzung auf NTFS, APFS und gängigen Linux-Dateisystemen verifizieren.
4. App-Icons, Metadaten und native Paketierung ergänzen: MSI/MSIX oder Installer für Windows, signiertes/notarisiertes DMG/PKG für macOS, DEB/RPM/AppImage/Flatpak für Linux.
5. Updates und Installationspfade dokumentieren, ohne Online-Zwang für die Office-Funktionen.
6. x86-64- und ARM64-macOS-Builds sowie Linux-Architektur-/Distributionsmatrix ergänzen.

## Keine falschen Kompatibilitätsversprechen

Wir behaupten nicht, eine Plattform sei produktionsreif, nur weil Rust darauf kompiliert. Eine Plattform gilt erst dann als freigegeben, wenn Installation, Start, Bearbeitung, Speichern, Wiederöffnen, Export und die wichtigsten nativen Integrationen auf dieser Plattform getestet sind.
