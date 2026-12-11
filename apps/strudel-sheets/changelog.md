# StrudelSheets Changelog

## [Unreleased]
- Created the application specification and initial scope.
- Added initial interactive spreadsheet grid (12 columns × 40 rows), sheet creation/switching, cell editing, formula result display, open/save/save-as and cell-level undo/redo.
- Added versioned workbook serialization and safe shared file persistence.
- Added arithmetic formulas with precedence, parentheses, unary operators and cell references; explicit division-by-zero, circular-reference and invalid-value errors.
