# StrudelText Changelog

## [Unreleased]
- Replaced the generic preview shell with a native Rust editor application.
- Added a versioned .stext JSON prototype document format.
- Added local .stext open/save and TXT import/export.
- Added guarded document loading, typed errors and temporary-file safe saves.
- Added New/Open/Save shortcuts and unsaved-change confirmation for New/Open.
- Added word, character and line counts, zoom and font-size controls.
- Added first-pass English, German and Italian UI strings.
- Added document-model unit tests and detailed product analysis.

- Added bounded undo/redo history with keyboard and toolbar controls.
- Added interactive A4/Letter paper selection and configurable page margins that persist in the document.

## Compatibility note
This is an early plain-text editing slice. Rich-text formatting, true page layout and Microsoft Office file compatibility are not implemented yet.
- Added strict native-document validation for metadata, text size, page dimensions and margins on load/save.\n