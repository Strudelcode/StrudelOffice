# StrudelOffice — performance acceptance targets

All values below are engineering targets for profiling, not measured results. Record baseline and p95/p99 results before changing thresholds. A regression is actionable only when reproduced on the same hardware, build profile and fixture.


## Startup and windowing

### 01. Cold launch
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Warm launch
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Window restore
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Settings decode
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Font discovery
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. First frame
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Window minimize
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Window occlusion
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Focus loss
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Window resize
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Multi-monitor move
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. High-DPI resize
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Idle wake-up
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Shutdown
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Crash recovery
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. App switching
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Theme switch
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Language switch
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Recent files
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. First run
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## StrudelText document memory

### 01. Empty document
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. One page
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Ten pages
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Hundred pages
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Long paragraph
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Many short paragraphs
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Unicode-heavy document
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Large paste
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Undo history
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Redo history
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Piece-table growth
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Piece-table compaction
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Search index
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Outline index
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Review metadata
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Bookmarks
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Comments
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Autosave snapshot
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Open document
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Close document
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## StrudelText interaction latency

### 01. Single character insert
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Backspace
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Delete selection
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Paste small block
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Paste large block
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Undo
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Redo
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Find next
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Replace one
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Replace all
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Caret move
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Selection drag
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Scroll viewport
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Change paragraph style
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Change font size
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Toggle bold
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Add bookmark
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Resolve comment
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Update outline
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Save request
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## StrudelSheets memory

### 01. Empty workbook
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. One sheet
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Ten sheets
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. One thousand cells
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Fifty thousand cells
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Large text cells
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Formula cache
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Dependency graph
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Undo history
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Clipboard staging
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. CSV preview
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Query result window
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Scenario overlay
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Conditional formatting
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Chart model
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Table view
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Audit report
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Validation rules
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Hidden row metadata
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Open workbook
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## StrudelSheets calculation

### 01. Visible formula
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Edited formula
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Single dependency
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Long dependency chain
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Wide dependency graph
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Cross-sheet reference
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Range aggregate
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Nested function
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Circular reference
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Invalid formula
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Large formula
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Many dirty cells
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Repeated edit burst
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Visible-only recalc
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Background recalc
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Cancelled batch
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Priority promotion
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Cache invalidation
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Formula error propagation
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Workbook-wide recalc
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## StrudelSlides memory

### 01. Empty deck
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. One slide
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Fifty slides
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Five hundred slides
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Many text objects
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Large notes
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Spatial index
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Selection set
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Undo history
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Timeline tracks
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Keyframes
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Theme catalog
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Layout catalog
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Accessibility tree
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Quality report
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Presenter mode
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Thumbnails
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Media metadata
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Open deck
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Save deck
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## Rendering and paint work

### 01. Small viewport
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Large viewport
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Zoom in
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Zoom out
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Pan canvas
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Many off-screen objects
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Dense slide
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Long worksheet
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Long document
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Theme switch
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Selection overlay
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Grid lines
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Text wrapping
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Chart preview
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Animation sample
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Presenter frame
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Occluded window
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Minimized window
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Background window
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Restore from idle
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## File operations

### 01. Small native save
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Large native save
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Atomic replace
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Backup write
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Recovery checkpoint
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. JSON parse
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. JSON serialize
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. CSV parse
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. CSV export
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. HTML export
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Markdown import
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Malformed input
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Oversized input
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Read-only target
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Low disk space
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Slow disk
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Removable drive
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Network path
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Unicode path
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Long path
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## Scheduler and background work

### 01. Empty queue
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. One queued item
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Large pending queue
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Priority promotion
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Duplicate coalescing
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Cancellation
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Batch yield
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Time budget
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Depth budget
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Idle suspension
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Window occlusion
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Focus suspension
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Shutdown cancellation
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Recovery write
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Autosave debounce
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Metrics disabled
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Metrics enabled
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Metric eviction
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Diagnostic eviction
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Task fairness
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## Memory safety limits

### 01. Document hard cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Workbook hard cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Presentation hard cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Undo byte cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Cache entry cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Cache byte cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Import byte cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Import row cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Import column cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Query row cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Join output cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Scenario change cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Timeline track cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Keyframe cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Diagnostic ring cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Recent file cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Text field cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Comment field cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Metadata cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Streaming save cap
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## Power and idle behavior

### 01. Unfocused idle
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Minimized idle
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Occluded idle
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. No pending autosave
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Pending autosave
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Background calculation
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Background thumbnail
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Periodic cleanup
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Metrics sampling
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Timer wake-up
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Window restore
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Input resumes
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Autosave resumes
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Save completion
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Presenter active
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Presenter paused
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Long idle
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Laptop battery
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Low-power CPU
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. System sleep
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## Build and packaging

### 01. Debug build
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Release build
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Clean build
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Incremental build
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Link step
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Binary strip
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Windows packaging
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Linux packaging
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. macOS packaging
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Installer launch
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Installer repair
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Uninstall cleanup
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Update download
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Update verify
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. Update rollback
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Missing runtime
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. Missing graphics dependency
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Offline build cache
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Dependency lock
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Artifact inspection
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## Quality and accessibility

### 01. Large heading tree
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 02. Many bookmarks
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 03. Many comments
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 04. Many tasks
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 05. Long alt text
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 06. Missing alt text
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 07. Low contrast
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 08. Tiny font
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 09. Dense text
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 10. Focus traversal
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 11. Reading order
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 12. Keyboard-only flow
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 13. Screen reader announcements
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 14. Long localized labels
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: minimize repeated allocation by reusing compact indexes and stable identifiers.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 15. German locale
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: no full-document or full-workbook clone on the hot path.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 16. Italian locale
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: bounded work per frame; defer non-visible work until idle.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 17. High contrast
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: memory growth must be attributable to a documented bounded cache or history.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 18. Reduced motion
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: cancellation must stop queued work without corrupting canonical model state.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 19. Presenter notes
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: p95 interactive response should remain within one 60 Hz frame where feasible.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.

### 20. Quality report
- **Measurement:** Capture elapsed time, allocated bytes, retained bytes and work units for this path.
- **Acceptance:** Target: large inputs must be rejected before allocating their full decoded representation.
- **Comparison:** Compare idle, typical and stress fixtures; report median, p95 and worst observed value.
- **Failure action:** Add a deterministic regression fixture and document the limiting resource.


## Profiling protocol

- Keep the machine plugged in and close unrelated workloads for baseline runs.
- Record CPU model, physical memory, operating system, display scale and graphics backend.
- Measure cold and warm starts separately; do not average them into one number.
- Measure the application while focused, unfocused, occluded and minimized.
- Keep profiling instrumentation opt-in and bounded; verify disabled instrumentation has negligible cost.
- Report both peak and steady-state resident memory; distinguish allocator reservation from live document data.
- Profile empty documents and workbooks first, then increase content in controlled steps.
- Never infer a performance improvement from source line count or from a successful compile alone.
