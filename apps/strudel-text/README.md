# StrudelText

**StrudelText is the word processor in StrudelOffice.**

Its goal is to provide a complete, polished document workflow comparable to mainstream word processors, with a Rust-native interface and offline-first operation.

## Scope

Rich text editing, styles, page layout, headers and footers, tables, images, lists, navigation, find/replace, printing, PDF export and staged advanced authoring tools.

## Formats

DOCX, ODT, RTF and TXT; PDF export. Compatibility is incremental and must be backed by fixtures and round-trip tests.

## Engineering

The semantic document model and editing engine belong in shared domain crates (`text-model`, `text-engine`); this app owns composition and UI.

See `todo.md`, `todo-completed.md` and `changelog.md`. Follow the repository's `instruction.md`.
