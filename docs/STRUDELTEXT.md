# StrudelText (Writer) — application documentation

## Overview

StrudelText is the word processor of StrudelOffice. Its UI is in
`crates/strudel-web/src/writer_ui.rs`; the document model is in
`crates/strudel-core/src/writer.rs`; DOCX import/export is in
`crates/strudel-core/src/docx.rs`; spell checking is in
`crates/strudel-core/src/spell.rs`.

## Architecture and data model

- `Document` holds `PageSetup`, paragraphs (`Paragraph` with `Vec<Run>`),
  `Table`s, `TextBox`es, `DocShape`s, `Footnote`s, `Comment`s, `Revision`s,
  headers/footers, TOC entries, merge recipients and the page layout data.
- Formatting is stored on runs and paragraphs and is serialized to
  `.strudel.json` and mapped to DOCX (styles, run properties, paragraph
  properties, tables, images, headers/footers, page size/margins).
- Pagination (`Document::pages...`, `page_count_estimate`) estimates breaks
  from paragraph heights, images with text wrap and footnote areas.
- Undo/redo history is kept in the UI as document snapshots (core provides
  revision helpers).
- Autosave key: `localStorage["strudel.writer.draft"]`.

## Implemented features

- Editing: typing, selection, clipboard, undo/redo, find/replace bar,
  word count, character/page counts.
- Formatting: font family and size, bold, italic, underline, strikethrough,
  text color, highlight, alignment (left/center/right/justify), line and
  paragraph spacing, indent, bulleted and numbered lists (9 levels), style
  gallery (Normal, Title, Heading 1/2, Quote), format painter.
- Layout: page sizes (A4, A5, Letter), margins, portrait/landscape, page
  breaks, header, footer, page numbers, two columns, ruler (horizontal and
  vertical), zoom, narrow-window page scaling, "Seite einrichten" dialog.
- Insert: tables (rows/columns editable, merge/split, borders, header row
  repeat, context tab "Tabelle"), images (crop at eight handles or percent
  fields, size, position, wrap modes, context tab "Bild", DOCX round-trip),
  shapes (rectangle, ellipse, line, arrow), text boxes, hyperlinks,
  special characters (date, time), table of contents (insert/update), page
  break, footnotes.
- Review: spell check dialog with DE/EN dictionaries, ignore/ignore all,
  add to dictionary, change/change all; comments with replies and author;
  track changes (accept/reject single/all, view all/final/original);
  find/replace with case option and highlighted matches.
- Mail merge ("Sendungen"): recipient list stored in the browser, placeholder
  insertion, finish creates one document per recipient, print all.
- File: open/save DOCX and `.strudel.json`, save as dialog, print preview and
  print/PDF via browser print dialog, autosave.

## Known limitations

- Pagination is estimated from paragraph heights; no full line-breaking
  engine. Text inside tables does not count for page breaks.
- Header/footer apply to the whole document.
- Images anchored with wrap: text flow is approximated; the exact wrap
  distance is not preserved. DOCX re-import keeps size, crop, position and
  wrap mode.
- DOCX export writes columns (`w:cols`), text boxes and simple shapes at a
  fixed position, paragraph borders, footnotes (`footnotes.xml`), a TOC
  field, comments with replies and tracked changes. It does not write:
  embedded fonts, endnotes, fields/cross-references or hyperlinks; shapes
  in old VML form or other shape kinds are reported as import notes.
- ODT is not supported. PDF is browser print only.
- Endnotes, fields/cross-references and hyperlinks are not implemented.

## TODO (open)

- Real line breaking and pagination; table rows split across pages.
- Endnotes; DOCX export of footnotes and TOC fields.
- ODT import/export.
- Fields, cross-references and hyperlinks.

## Completed TODO

- Table tools context tab (round O1a).
- Comments and track changes (earlier rounds).
- Mail merge tab with recipients and placeholders (round O3c).
- Spell check dialog and dictionaries (round P9/P15).

## Testing

- Core: `crates/strudel-core/src/writer.rs` unit tests (word count, lists,
  styles, page breaks, columns, footnotes, TOC, tables, images, comment and
  revision helpers), `docx.rs` import/export tests, `roundtrip.rs` DOCX
  round-trip for `testdata/*.docx`, spell tests in `spell.rs`.
- Browser: `tests/browser/test_regressions.py`, `test_print_import_export.py`,
  `test_i18n.py`, `test_i18n_v2.py`, `test_user_data.py`.

## Changelog

- 2026-12-28: P1 documentation sync (limits and export lists match the code).
- 2026-12-28: documentation added; no Writer code changes in this round.
- 2026-12-27: chooser text updated; Settings dialog removed (language is in
  the top bar).
- Earlier: see `git log -- crates/strudel-core/src/writer.rs`.
