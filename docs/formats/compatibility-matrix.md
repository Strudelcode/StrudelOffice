# File Format Compatibility Matrix

This matrix is a target and test plan, not a claim of current support.

| Format | App | Import | Export | Test focus |
|---|---|---:|---:|---|
| DOCX | StrudelText | Planned | Planned | Styles, sections, tables, images, headers, fields |
| ODT | StrudelText | Planned | Planned | Styles, page layout, tables, images |
| RTF | StrudelText | Planned | Planned | Character and paragraph formatting |
| TXT | StrudelText | Planned | Planned | Encoding and line endings |
| PDF | All | Later/limited | Planned | Text, fonts, images, page size and print fidelity |
| XLSX | StrudelSheets | Planned | Planned | Formulas, references, styles, sheets, charts |
| ODS | StrudelSheets | Planned | Planned | Formulas, styles, sheets and named ranges |
| CSV | StrudelSheets | Planned | Planned | Encoding, delimiters, quoting and locale |
| PPTX | StrudelSlides | Planned | Planned | Layouts, masters, shapes, images, notes, transitions |
| ODP | StrudelSlides | Planned | Planned | Layouts, styles, shapes and media |

## Compatibility levels

- **L0 — Detect:** recognize the file and report its format.
- **L1 — Read basic:** preserve and display common content.
- **L2 — Edit and save:** edit supported content without losing it.
- **L3 — Round-trip:** open, save and reopen while preserving supported content.
- **L4 — Advanced fidelity:** handle advanced layout, formulas, charts, media and metadata.

Every implemented level needs fixtures, automated assertions and a documented list of unsupported features.
