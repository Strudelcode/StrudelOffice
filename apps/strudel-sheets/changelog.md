## 2026-12-18 — Multi-condition table filtering
- Exposed the existing filter engine's two-condition AND/OR behavior in the table viewer.
- Added a second independently configured column, comparison operator and value; both conditions support all nine existing text/numeric operators.
- Numeric conditions require finite numeric thresholds. An enabled but empty second condition is ignored, and the first condition may be left blank to use only the second.
- Added explicit Match all (AND) / Match any (OR) selection and a dedicated Apply conditions action.
- Clearing filters resets both conditions. Corrected the empty-filter identity so an empty OR filter retains all source rows instead of hiding every row; added regression coverage.
- Kept filter construction bounded to two terms in the UI; the underlying engine retains its broader 64-term limit.

## 2026-12-18 — Filtered table export
- Added an action to export every row in the current filtered/sorted table snapshot into a new worksheet; it exports the full result, not only the current page.
- Source formulas are exported as their evaluated snapshot values, while blank cells remain sparse and text/numeric values retain their types.
- Enforced the 250,000-cell export ceiling before creating the destination sheet. Sheet insertion and every destination cell are checked against workbook protection.
- Writes use the workbook's atomic batch mutation; failed authorization or writes remove the temporary worksheet, and successful exports switch to the new sheet without modifying the source.

## 2026-12-18 — Table analysis controls and numeric safety
- Replaced the table viewer's fixed contains-only filter with a selectable operator: contains, equals, not-equals, starts-with, ends-with, less-than, at-most, greater-than and at-least.
- Numeric comparison operators parse a finite numeric threshold and reject invalid input rather than silently treating it as text.
- Added per-column source statistics to the table viewer: numeric/text/blank counts, sum, average, minimum and maximum.
- Hardened column summaries against floating-point overflow; an unrepresentable sum or average now returns a visible table-operation error instead of exposing infinity.
- Added a regression test for numeric summary overflow.

## 2026-12-18 — Multi-key table sorting and pivot field labels
- Extended the saved-table viewer with an optional secondary sort key and independent ascending/descending direction. The existing stable sort engine now receives both keys.
- Added regression coverage proving that secondary keys resolve primary-key ties without disturbing deterministic source-row ordering.
- Pivot configuration now displays the source header-to-index mapping, so row, column, value and filter fields can be selected without guessing numeric column positions.

## 2026-12-18 — Pivot result export
- Added an export action that writes the current pivot snapshot into a newly created worksheet as real editable cell values.
- The output includes row and column labels, row totals, column totals and the grand total.
- Worksheet names are generated without collisions. Insert-sheet and destination-cell protection checks run before writing.
- If authorization or the atomic batch write fails, the temporary worksheet is removed instead of leaving a partial export.
- Export intentionally writes raw aggregate values even when the preview is displayed as percentages.

## 2026-12-18 — Pivot filters and percentage analysis
- Added a case-insensitive contains filter to the pivot source pipeline, with source/filtered row counts in the result status.
- Added value display modes for raw values, percentage of row, percentage of column and percentage of grand total.
- Percentage calculations safely return no value for zero/non-finite denominators instead of rendering NaN or infinity.
- Added regression coverage for percentage denominators and zero-total handling.

## 2026-12-18 — Interactive pivot-table workflow
- Connected the existing bounded pivot aggregation engine to the StrudelSheets interface.
- Added source-range and header selection, row/column grouping fields, and Sum, Count, Average, Minimum, Maximum and Product aggregations.
- Added a refreshable pivot result grid with row totals, column totals and grand total. The operation reads a worksheet snapshot and never rewrites source cells.
- Added validation/error feedback for invalid field selections and source ranges; results are explicitly identified as snapshots that must be refreshed after source edits.

## 2026-12-17 — Multi-criteria aggregate formulas
- Added bounded COUNTIFS, SUMIFS and AVERAGEIFS with up to 32 criteria pairs, per-range shape checks and finite-result validation.
- Criteria ranges are evaluated through the worksheet resolver and compared numerically without materializing a second workbook copy.

## 2026-12-17 — Conditional aggregate formulas
- Added bounded numeric COUNTIF, SUMIF and AVERAGEIF evaluation over resolver-provided ranges, including optional sum ranges and shape validation.
- Empty AVERAGEIF match sets return a calculation error rather than NaN; result finiteness is checked.

## 2026-12-17 — Compiled AST worksheet entry point
- Added `Worksheet::value_compiled` to evaluate the bounded tokenized formula AST against real worksheet cells and ranges.
- Added a worksheet-backed resolver with bounded range expansion, numeric type checks and error mapping; the legacy evaluator remains the default until differential compatibility coverage is complete.
- Added workbook-level tests for SUM over a range, MATCH/XMATCH, text-range rejection and parity on a basic arithmetic formula. Tests are authored, not executed.

## 2026-12-17 — Formula lookup integration
- Added numeric MATCH and XMATCH formula evaluation over resolver-provided ranges, including exact/approximate matching, reverse search and verified binary modes.
- Corrected next-larger linear lookup to return the nearest qualifying forward result. Text wildcard matching remains available in the standalone lookup engine but is not yet exposed by the numeric-only formula resolver.

## 2026-12-17 — Lookup and reference engine
- Added borrowed-range lookup primitives for exact/approximate matching, forward/reverse search and verified binary search.
- Added XLOOKUP, VLOOKUP, HLOOKUP and INDEX cell/row/column selection primitives, plus bounded wildcard matching with tilde escaping.
- Rectangular shape, index, sort-order, finite-number and resource limits are checked before returning results. Formula parser/UI wiring remains a follow-up; tests are authored, not executed.

## 2026-12-15 — Worksheet replacement integrity
- `Workbook::replace_sheet` now enforces case-insensitive worksheet-name uniqueness just like sheet creation, rename and file decoding.
- Rejected replacements leave the existing worksheet and its cells unchanged. Added a regression test (not executed).

## 2026-12-15 — Trigonometry and combinatorics
- Added PI, RADIANS, DEGREES, SIN/COS/TAN, ASIN/ACOS/ATAN/ATAN2 and hyperbolic SINH/COSH/TANH functions.
- Added FACT (bounded to the finite f64 factorial domain), GCD, LCM, COMBIN and PERMUT with integer/domain guards.
- Formula names may now contain digits after their leading letters, enabling standard `LOG10(...)` while keeping cell references such as `A10` unambiguous.
- Corrected SIGN(0) to return zero and added negative EVEN/ODD regression cases.
- Regression tests authored; not executed.

## 2026-12-15 — Expanded spreadsheet calculation functions
- Added bounded scalar math functions SIGN, TRUNC, EVEN, ODD, EXP, LN, LOGTEN and LOG, plus CEILING/FLOOR with explicit positive-significance rules.
- Added population/sample variance and standard deviation functions (VARP, STDEVP, VAR, STDEV).
- MEDIAN now sorts its owned argument buffer in place instead of cloning the full numeric list, reducing temporary allocations for range calculations.
- Added regression cases for signed rounding, statistical results and invalid logarithm/rounding domains. Tests are authored but not executed.

## 2026-12-15 — Lower-peak-memory workbook saves
- Workbook JSON is now serialized directly into the shared bounded temporary-file writer. The 64 MiB cap is enforced while streaming, avoiding an extra full-workbook `Vec<u8>` allocation.
- Existing workbook files are preserved if serialization fails or exceeds the cap. Tests remain unexecuted pending Rust/Cargo availability.

## 2026-12-15 — Atomic batch editing
- Added `Worksheet::set_many`: the entire batch is address/value validated before any changes are applied; repeated coordinates resolve deterministically to the final supplied value.
- Formula graph edges are updated for changed formula cells and transitive cached dependants are invalidated once for the combined batch.
- TSV paste now uses the batch path, collects undo entries once, trims history once and rejects clipboard payloads larger than 4 MiB before TSV parsing.
- Added tests for validation atomicity, duplicate addresses, transitive invalidation and no-op cache retention. Execution remains pending a Rust toolchain.

- Dependency edge counts are maintained incrementally, avoiding a full graph scan on each ordinary cell edit.
## 2026-12-15 — Formula evaluation safety and allocation reduction
- Formula recursion now tracks compact numeric cell coordinates rather than allocating address strings for the visiting set. Range evaluation also looks up compact coordinates directly instead of formatting an address and cloning each cell input for every range member.
- Added a 512-formula dependency-depth limit and a 128-level parser nesting limit to prevent adversarial formula chains or nested expressions from exhausting the stack.
- Added regression tests for dependency-depth and parser-nesting limits.

## 2026-12-15 — Incremental formula dependency tracking
- Added a reverse dependency graph for direct cell references and bounded range references. Editing an input now invalidates only cached formulas that depend on that cell, including transitive dependants; unrelated cached formulas remain available.
- Formula definitions update their graph edges when edited. Range clearing, sorting, workbook cloning and file decoding rebuild the graph safely.
- Dependency graph storage is bounded to 250,000 edges and range expansion to 10,000 cells. If graph extraction or its memory bound cannot be guaranteed, the engine falls back to safe whole-sheet cache invalidation.
- Added regression tests for transitive invalidation, unrelated formula preservation, range dependencies, formula rewiring, load-time rebuild and safe fallback.

## 2026-12-15 — Formula calculation cache
- Added a disposable worksheet formula-result cache capped at 4,096 fixed-size numeric entries. Cell-input edits, range clears and sorting invalidate cached results to prevent stale calculations.
- Formula cache memory is included in the worksheet retained-heap estimate; regression coverage checks cache reuse and invalidation.

## 2026-12-15 — Editing workflow expansion
- Added persistent cell formatting (font emphasis, text/fill colours, number formats), row/column sizing and visibility, range clearing/sorting and formula-aware sort keys. Expanded formula functions with MEDIAN, PRODUCT, INT and MOD.

# StrudelSheets Changelog

## [Unreleased]
- Replaced per-cell heap-allocated address keys with compact numeric row/column coordinates in memory. The serialized workbook remains backward-compatible with address keys such as `A1`; duplicate normalized addresses are rejected during decoding.
- Bounded undo/redo by an 8 MiB estimated memory budget; TSV paste now validates the full destination range and trims history once per paste batch.
- Added retained-heap estimates for populated worksheet/workbook data, including owned cell text and formatting strings.
- Created the application specification and initial scope.
- Added initial interactive spreadsheet grid (12 columns × 40 rows), sheet creation/switching, cell editing, formula result display, open/save/save-as and cell-level undo/redo.
- Added versioned workbook serialization and safe shared file persistence.
- Added arithmetic formulas with precedence, parentheses, unary operators and cell references; explicit division-by-zero, circular-reference and invalid-value errors.

- Added SUM, AVERAGE, MIN, MAX, COUNT, ABS, ROUND, SQRT and POWER formula functions, including bounded range references.
- Added an editable formula bar and cell-address navigation box.
- Added basic keyboard navigation, single-cell copy, bounded TSV paste and a capped cell-edit history.
- Added worksheet rename/removal and recent workbook reopen/clear-history controls.
- Protected unsaved workbook changes before opening another workbook or replacing a worksheet from CSV.
- Added Ctrl/Cmd+N, O, S and Shift+S workbook shortcuts, plus safe new/open guards for unsaved changes.
- Added a visible list of supported formula functions and bounded formula input and workbook cell-address validation.
- Made the 12 × 40 grid viewport follow the selected cell's row/column block, so the address box can navigate to distant cells without rendering the entire workbook.
- Formula-bar and cell-address edits now commit when focus changes; formula content refreshes when switching worksheets.


## 2026-12-15 — Workbook resource limits and sparse formatting
- Added a 64 MiB workbook input/output ceiling, enforced before direct JSON decode and before file contents are allocated by the bounded reader.
- Added limits for worksheet count, per-sheet and total populated cells, and per-sheet row/column metadata. Mutation and format paths enforce the per-sheet cell limit before changing state.
- Setting a cell to default formatting no longer allocates a blank cell; clearing formatting removes blank style-only entries.
- Added tests for direct decode limits, sparse default formatting and cell-cap rejection. Tests are not yet executed.

- Follow-up: workbook-level setters now enforce the total populated-cell budget across all worksheets. Single-cell edits, paste, undo/redo and formatting use the guarded API; batch capacity checks account for cells removed in the same atomic operation.

- Source review found and fixed literal `\\n` sequences in two Rust code blocks (cell-value formatting and number-format rendering) that were not valid source newlines.

- Added a 1 MiB per-cell text ceiling and a 16 MiB aggregate text/formula budget per workbook. CSV sheet replacement is checked against workbook-wide cell, metadata and text budgets before replacing the active worksheet.
- Bounded worksheet names to 255 bytes, workbook names to 4 KiB, and row/column dimension/visibility metadata to 100,000 entries per sheet and 250,000 across the workbook. UI dimension and hide/show changes use the guarded workbook API.

## 2026-12-16 — Formula dependency graph
- Added deterministic precedent/dependent indexes, cycle detection, transactional edge replacement and bounded transitive invalidation.
- Added 250 stress cases for multi-level dependency propagation and reverse-edge consistency.
- The graph remains a model foundation until workbook formula edits and sheet lifecycle events are connected.


## 2026-12-16 — Dependency graph correctness
- Fixed a malformed collection import in the dependency graph module.
- Reduced invalidation result de-duplication from repeated vector scans to ordered-set membership.
- Added regression cases for transactional rollback and dependency-before-dependent ordering. Tests are authored but not executed.


## 2026-12-16 — Financial and formula function expansion
- Added guarded financial functions PV, FV, PMT, NPER, NPV, IRR, SLN, SYD and DDB and connected them to the formula AST evaluator.
- Expanded math/logical functions, including combinatorics, angle conversions, inverse/hyperbolic trigonometry, IFERROR, IFNA, IFS and CHOOSE.
- Added regression coverage for common annuity, NPV, depreciation, IRR and invalid-input cases. Tests are authored but not executed.


## 2026-12-17 — Date and time calculation engine
- Added Gregorian date validation and arithmetic, ISO date parsing, weekday/day-of-year helpers, Excel 1900 date serial conversion with explicit handling of the fictitious serial 60, and fractional-day time values.
- Added DATE/TIME component helpers, YEAR/MONTH/DAY/HOUR/MINUTE/SECOND, EDATE/EOMONTH, WORKDAY/NETWORKDAYS and 30/360 day-count conventions.
- This is a standalone bounded engine; formula AST registration and worksheet cell-format integration remain follow-up work. Tests are authored, not executed.


## 2026-12-17 — Calendar formulas in the formula AST
- Registered DATE/TIME component functions, YEAR/MONTH/DAY/HOUR/MINUTE/SECOND, EDATE/EOMONTH, WORKDAY/NETWORKDAYS, DAYS and DAYS360 in the formula evaluator.
- Added optional bounded holiday-range support for WORKDAY and NETWORKDAYS and corrected DAYS argument ordering.
- Tests are authored but not executed; date-formatted cell display and locale-aware parsing remain open.


## 2026-12-17 — Validation registry and workbook protection
- Added a workbook-level validation registry with bounded ranges, per-cell validation, reject/warn/allow actions, batch diagnostics, paste validation and atomic range shifts.
- Added local workbook/sheet protection policy, access levels, editable ranges, locked-cell exceptions and audit events. This is not file encryption.
- Added focused tests; they are authored but not executed.
