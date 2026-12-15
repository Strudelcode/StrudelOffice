# Local development and testing

## 0. Get the testable branch

The newest work is currently on the pull-request branch, not on `main`. Clone that branch directly:

```bash
git clone --branch foundation/office-architecture https://github.com/Strudelcode/StrudelOffice.git
cd StrudelOffice
```

If you already cloned the repository:

```bash
git fetch origin
git switch foundation/office-architecture
git pull
```

This repository contains three separate native Rust desktop programs. Run each from the repository root; no web server, Node.js, database, account or internet connection is needed at runtime. The first Cargo build needs internet access to download crates.

## 1. Install prerequisites

Install Rust through [rustup](https://rustup.rs/). The repository `rust-toolchain.toml` selects the stable channel and installs `rustfmt` and `clippy`.

### Windows 10/11

1. Install Visual Studio 2022 Build Tools with the **Desktop development with C++** workload (MSVC compiler and Windows SDK).
2. Install Rust using rustup and select the **MSVC** toolchain when prompted.
3. Close and reopen PowerShell.
4. From the repository root, verify `rustc --version` and `cargo --version`.

### macOS

Install Xcode Command Line Tools (`xcode-select --install`), then install Rust using rustup.

### Ubuntu/Debian Linux

Install native windowing and build dependencies:

```bash
sudo apt update
sudo apt install build-essential pkg-config libx11-dev libxkbcommon-dev libwayland-dev libxkbcommon-x11-0 libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libegl1-mesa-dev libgl1-mesa-dev
```

Other distributions need equivalent X11, Wayland, EGL/OpenGL and compiler development packages.

## 2. Start an application

### Windows PowerShell

```powershell
.\scripts\run.ps1 -App text
.\scripts\run.ps1 -App sheets
.\scripts\run.ps1 -App slides
```

Build optimized release versions instead:

```powershell
.\scripts\run.ps1 -App all -Profile release -BuildOnly
```

### macOS / Linux

Make scripts executable once:

```bash
chmod +x scripts/run.sh scripts/test.sh
```

Then run:

```bash
./scripts/run.sh text
./scripts/run.sh sheets
./scripts/run.sh slides
./scripts/run.sh all release build
```

Direct Cargo commands also work:

```bash
cargo run -p strudel-text
cargo run -p strudel-sheets
cargo run -p strudel-slides
```

## 3. Run local quality checks

Windows:

```powershell
.\scripts\test.ps1
```

macOS / Linux:

```bash
./scripts/test.sh
```

These run formatting, workspace compilation, all tests and Clippy. They do not upload source code or start GitHub Actions.

## 4. What to test in the apps

- **StrudelText:** create a document, type text, test undo/redo, find/replace, page setup, save, close and reopen a TXT/native document.
- **StrudelSheets:** enter values in cells, try `=SUM(A1:A5)`, `=LOG10(100)` and `=AVERAGE(A1:A5)`, paste tab-separated cells, add/rename sheets, import/export CSV, save and reopen.
- **StrudelSlides:** add/duplicate slides, insert text and shapes, move/resize objects, test multi-selection/alignment, edit notes and background, save and reopen.

## 5. Current prototype limitations

This is a testable early application foundation, not a finished Office replacement. Native JSON persistence, TXT/Markdown/HTML export, CSV workflows and the currently implemented editor/grid/slide-canvas interactions are the available test surface. DOCX, XLSX, PPTX, ODT, ODS, PDF export, printing, installer packaging and full accessibility support are not yet implemented. Some advanced operations are still planned.

## Troubleshooting

- If PowerShell blocks a local script, run it from a normal PowerShell session with an appropriate execution policy for your machine; do not disable system policy globally.
- If a native Linux window fails to open, check the desktop session and X11/Wayland/EGL runtime/development libraries.
- If Cargo reports a compiler or linker error, keep the complete first error and command output; later diagnostics may be cascading errors.
- The first build can take several minutes while dependencies compile. Later starts reuse Cargo build cache.
