# StrudelOffice

**A native, offline-first office suite built in Rust.**

StrudelOffice is a long-term project to create three capable desktop productivity applications with a shared foundation:

| Application | Purpose | Primary formats |
|---|---|---|
| **StrudelText** | Word processing | DOCX, ODT, RTF, TXT, PDF |
| **StrudelSheets** | Spreadsheets and calculation | XLSX, ODS, CSV, PDF |
| **StrudelSlides** | Presentations | PPTX, ODP, PDF |

The goal is deep, practical feature parity with familiar office workflows—not a superficial visual clone. Each application should feel polished, predictable and efficient while retaining its own identity.

## Project principles

- **Rust-first:** application logic, data models, rendering, storage and tests are implemented in Rust.
- **Offline by default:** opening, creating, editing, saving, exporting, printing and searching documents must work without an internet connection.
- **No AI features:** no AI assistants, generated content, cloud inference or hidden AI dependencies.
- **Local ownership:** documents remain on the user's device unless the user explicitly exports or shares them.
- **Three languages:** English (`en`), German (`de`) and Italian (`it`) are supported throughout the product.
- **Interoperability:** prioritize reliable import/export for common Microsoft Office and open document formats.
- **Accessibility and quality:** keyboard-first workflows, screen-reader considerations, high-DPI support, clear error handling and automated tests.
- **Free and open source:** use permissively licensed dependencies and document every third-party license.

## Applications

- [StrudelText](apps/strudel-text/README.md) — [app logo](assets/apps/strudeltext.svg)
- [StrudelSheets](apps/strudel-sheets/README.md) — [app logo](assets/apps/strudelsheets.svg)
- [StrudelSlides](apps/strudel-slides/README.md) — [app logo](assets/apps/strudelslides.svg)

The supplied vector master logos are stored in [assets/apps](assets/apps/README.md).

## Documentation

- [Project instructions](instruction.md) — mandatory rules for every contributor and agent.
- [Product and technical specification](docs.md)
- [Architecture](ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## Repository structure

```text
StrudelOffice/
├── apps/                 # User-facing applications
├── crates/               # Shared Rust libraries
├── assets/               # Original icons, themes and bundled resources
├── docs/                 # Product, UX, format and engineering documentation
├── tests/                # Cross-application and compatibility fixtures
├── scripts/              # Rust/tooling automation only
├── instruction.md        # Rules for all contributors and agents
├── docs.md               # Main product specification
├── ARCHITECTURE.md
├── ROADMAP.md
└── Cargo.toml            # Rust workspace root
```

## Current status

The repository currently contains the Rust workspace, three initial application shells, shared UI foundation, localization scaffolding and the supplied application branding. The editing engines and Microsoft Office format compatibility are still planned work.

Feature parity is a long-term objective. It must be measured by documented workflows and compatibility tests; it must never be claimed merely because a toolbar button or menu exists.

## Build

Run the workspace from the repository root:

```sh
cargo run -p strudel-text
cargo run -p strudel-sheets
cargo run -p strudel-slides
```

See the roadmap and each application's TODO before starting implementation.
