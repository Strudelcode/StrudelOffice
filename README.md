# StrudelOffice

**A native, offline-first office suite built in Rust.**

StrudelOffice is a long-term project to create three desktop productivity applications with a shared foundation:

| Application | Purpose | Primary formats |
|---|---|---|
| **StrudelText** | Word processing | DOCX, ODT, RTF, TXT, PDF |
| **StrudelSheets** | Spreadsheets and calculation | XLSX, ODS, CSV, PDF |
| **StrudelSlides** | Presentations | PPTX, ODP, PDF |

The goal is deep, practical feature parity with familiar office workflows—not a superficial visual clone. Each application has its own identity.

## Project principles

- Rust-only implementation for application logic, data models, rendering, storage and tests.
- Offline by default: core create, edit, save, export and print workflows work without internet.
- No AI features, generated content, cloud inference or hidden AI dependencies.
- Local ownership: documents remain on the user's device unless explicitly exported or shared.
- English, German and Italian throughout the product.
- Reliable import/export for common Microsoft Office and OpenDocument formats.
- Keyboard-first workflows, accessibility, high-DPI support and automated tests.

## Supported desktop platforms

Windows, macOS and Linux are first-class build targets. Cross-platform CI checks and native-runner portable builds are available through GitHub Actions and are intentionally manual-triggered to avoid consuming Actions minutes on every commit. Installers, signing/notarization and real-device GUI validation remain in progress. See [platform build notes](docs/PLATTFORMEN.md) and the [German user handbook](HANDBUCH.md).

## Applications

- [StrudelText](apps/strudel-text/README.md) — [full analysis](apps/strudel-text/Analyse.md)
- [StrudelSheets](apps/strudel-sheets/README.md) — [full analysis](apps/strudel-sheets/Analyse.md)
- [StrudelSlides](apps/strudel-slides/README.md) — [full analysis](apps/strudel-slides/Analyse.md)

## Design and performance

- [Visual theme rules](docs/design/THEMING.md)
- [Performance and memory strategy](docs/design/PERFORMANCE.md)

## Documentation

- [Project instructions](instruction.md)
- [Product and technical specification](docs.md)
- [Architecture](ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## Current status

- **StrudelText:** first Rust editor slice implemented: editable text, versioned local document prototype, open/save, TXT and Markdown import, TXT and HTML export, keyboard shortcuts, bounded undo/redo, recovery autosaves, recent documents, custom page setup, document cleanup tools and expanded writing statistics. Rich text, real pagination and Office file compatibility remain future work. See Analyse.md for exact limitations.
- **StrudelSheets:** first interactive grid and workbook/formula prototype; broad spreadsheet compatibility remains future work.
- **StrudelSlides:** first interactive slide canvas and presentation/object model; full presentation editing and PPTX compatibility remain future work.

Feature parity is a long-term objective. It must be measured by documented workflows and compatibility tests, never claimed merely because a toolbar button exists.

## Build

    cargo run -p strudel-text
    cargo run -p strudel-sheets
    cargo run -p strudel-slides
    cargo test -p strudel-text

See each application's TODO before starting implementation.
