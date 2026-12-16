# StrudelOffice — QA scenario matrix

This matrix turns application behavior into repeatable, observable checks. Each scenario is a proposed test case, not a claim that it has passed. Run the same case on Windows and Linux; add macOS once its native build is enabled.


## Shared startup and window lifecycle

### 01. cold launch
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cold launch path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. window restore
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the window restore path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. minimize suspension
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the minimize suspension path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. occlusion suspension
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the occlusion suspension path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. focus suspension
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the focus suspension path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. settings load
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the settings load path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. theme change
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the theme change path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. language change
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the language change path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. recent-file list
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recent-file list path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. corrupt settings
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the corrupt settings path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. missing settings
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing settings path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. single-instance policy
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the single-instance policy path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. window close
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the window close path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. dirty close prompt
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dirty close prompt path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. shutdown save
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the shutdown save path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. startup diagnostic
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the startup diagnostic path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. high DPI
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the high dpi path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. multi-monitor
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the multi-monitor path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. display scaling
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the display scaling path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. keyboard focus
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyboard focus path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. reduced motion
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the reduced motion path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. screen reader labels
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the screen reader labels path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. resource pressure
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the resource pressure path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. large recent history
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large recent history path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. invalid locale
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the invalid locale path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. missing font
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing font path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. read-only folder
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the read-only folder path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. temporary directory
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the temporary directory path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. crash recovery
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the crash recovery path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. portable paths
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the portable paths path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. permission denial
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the permission denial path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. window resize
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the window resize path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. window maximize
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the window maximize path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. window restore geometry
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the window restore geometry path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. idle repaint
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the idle repaint path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. background timer
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the background timer path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. app switch
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the app switch path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. first run
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the first run path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. upgrade settings
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the upgrade settings path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. unknown settings version
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the unknown settings version path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 41. settings migration
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the settings migration path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelText editing and storage

### 01. insert ASCII
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the insert ascii path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. insert multibyte UTF-8
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the insert multibyte utf-8 path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. delete at start
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the delete at start path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. delete at end
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the delete at end path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. replace selection
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the replace selection path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. empty selection
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty selection path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. large paste
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large paste path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. paste line endings
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the paste line endings path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. undo one edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the undo one edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. redo one edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the redo one edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. new edit clears redo
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the new edit clears redo path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. typing coalescing
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the typing coalescing path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. history byte cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the history byte cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. history entry cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the history entry cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. piece-table slice
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the piece-table slice path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. piece-table compact
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the piece-table compact path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. line index update
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the line index update path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. line count
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the line count path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. caret previous character
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the caret previous character path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. caret next character
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the caret next character path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. selection reverse
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the selection reverse path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. selection collapse
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the selection collapse path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. empty document
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty document path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. single huge paragraph
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the single huge paragraph path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. many short paragraphs
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the many short paragraphs path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. save atomicity
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save atomicity path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. save interrupted
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save interrupted path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. save read-only
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save read-only path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. open malformed file
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the open malformed file path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. open oversized file
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the open oversized file path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. recover autosave
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recover autosave path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. discard recovery
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the discard recovery path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. rename document
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the rename document path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. save as new path
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save as new path path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. export HTML escaping
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the export html escaping path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. import plain text
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the import plain text path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. import Markdown
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the import markdown path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. search forward
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the search forward path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. search backwards
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the search backwards path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. replace all bounded
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the replace all bounded path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 41. document statistics
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the document statistics path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelText styles and navigation

### 01. base style
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the base style path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. child style
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the child style path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. grandchild style
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the grandchild style path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. missing parent
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing parent path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. self inheritance
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the self inheritance path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. inheritance cycle
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the inheritance cycle path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. duplicate style name
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate style name path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. rename style
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the rename style path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. delete built-in style
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the delete built-in style path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. delete referenced style
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the delete referenced style path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. duplicate style
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate style path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. character override
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the character override path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. paragraph override
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the paragraph override path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. clear direct formatting
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the clear direct formatting path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. heading outline
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the heading outline path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. heading level gap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the heading level gap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. duplicate heading
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate heading path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. empty heading
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty heading path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. bookmark create
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the bookmark create path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. bookmark rename
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the bookmark rename path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. bookmark collision
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the bookmark collision path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. bookmark delete
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the bookmark delete path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. comment anchor
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the comment anchor path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. comment reply
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the comment reply path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. resolve comment
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the resolve comment path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. reopen comment
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the reopen comment path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. task open
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the task open path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. task in progress
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the task in progress path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. task done
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the task done path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. task reopen
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the task reopen path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. anchor insert before
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the anchor insert before path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. anchor delete overlap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the anchor delete overlap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. anchor stale revision
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the anchor stale revision path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. navigation parent
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the navigation parent path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. navigation child
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the navigation child path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. navigation lookup
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the navigation lookup path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. navigation offset rebase
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the navigation offset rebase path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. revision label
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the revision label path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. bounded workflow history
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the bounded workflow history path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. style migration
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the style migration path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelSheets grid and workbook

### 01. create workbook
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the create workbook path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. create worksheet
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the create worksheet path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. rename worksheet
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the rename worksheet path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. case-insensitive name collision
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the case-insensitive name collision path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. delete active sheet
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the delete active sheet path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. switch sheet
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the switch sheet path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. duplicate sheet
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate sheet path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. empty cell edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty cell edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. number cell edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the number cell edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. text cell edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the text cell edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. boolean cell edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the boolean cell edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. formula cell edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the formula cell edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. formula parse error
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the formula parse error path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. circular reference
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the circular reference path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. dependency invalidation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dependency invalidation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. transitive invalidation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the transitive invalidation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. large dependency chain
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large dependency chain path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. range formula
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the range formula path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. large range cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large range cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. hidden row
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the hidden row path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. hidden column
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the hidden column path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. row height
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the row height path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. column width
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the column width path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. cell format
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cell format path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. copy cell
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the copy cell path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. paste TSV
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the paste tsv path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. paste malformed TSV
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the paste malformed tsv path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. undo cell edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the undo cell edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. redo cell edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the redo cell edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. multi-sheet save
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the multi-sheet save path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. save atomicity
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save atomicity path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. open malformed workbook
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the open malformed workbook path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. open oversized workbook
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the open oversized workbook path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. workbook resource ceiling
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the workbook resource ceiling path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. formula cache eviction
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the formula cache eviction path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. visible viewport
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the visible viewport path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. scroll far range
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scroll far range path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. sort range
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the sort range path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. filter range
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the filter range path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. worksheet replacement
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the worksheet replacement path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelSheets query and import

### 01. numeric equals
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the numeric equals path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. numeric greater-than
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the numeric greater-than path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. text contains
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the text contains path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. case-sensitive filter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the case-sensitive filter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. case-insensitive filter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the case-insensitive filter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. empty predicate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty predicate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. multi-predicate filter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the multi-predicate filter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. multi-column sort
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the multi-column sort path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. stable sort ties
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the stable sort ties path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. sort descending
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the sort descending path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. column projection
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the column projection path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. zero-result query
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the zero-result query path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. pagination offset
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the pagination offset path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. pagination limit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the pagination limit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. group by one key
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the group by one key path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. group by multiple keys
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the group by multiple keys path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. count aggregate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the count aggregate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. sum aggregate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the sum aggregate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. average aggregate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the average aggregate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. median aggregate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the median aggregate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. minimum aggregate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the minimum aggregate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. maximum aggregate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the maximum aggregate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. range aggregate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the range aggregate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. distinct selected columns
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the distinct selected columns path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. inner join
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the inner join path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. left join unmatched rows
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the left join unmatched rows path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. full join unmatched rows
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the full join unmatched rows path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. join duplicate keys
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the join duplicate keys path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. join output ceiling
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the join output ceiling path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. CSV comma delimiter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the csv comma delimiter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. CSV semicolon delimiter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the csv semicolon delimiter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. CSV tab delimiter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the csv tab delimiter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. CSV pipe delimiter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the csv pipe delimiter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. quoted delimiter
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the quoted delimiter path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. escaped quote
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the escaped quote path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. quoted newline
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the quoted newline path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. ragged row
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the ragged row path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. duplicate headers
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate headers path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. empty header
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty header path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. type inference
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the type inference path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 41. import preview
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the import preview path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 42. column remapping
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the column remapping path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelSheets calculation and scenarios

### 01. visible formula priority
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the visible formula priority path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. edited cell priority
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the edited cell priority path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. background calculation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the background calculation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. duplicate schedule coalescing
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate schedule coalescing path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. priority promotion
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the priority promotion path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. cancel pending calculation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cancel pending calculation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. stale queue entry
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the stale queue entry path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. batch calculation cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the batch calculation cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. time budget yield
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the time budget yield path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. depth budget yield
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the depth budget yield path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. dirty region merge
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dirty region merge path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. dirty region separation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dirty region separation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. scenario create
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario create path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. scenario rename
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario rename path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. scenario duplicate name
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario duplicate name path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. scenario delete
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario delete path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. scenario overlay
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario overlay path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. stale baseline
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the stale baseline path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. scenario compare
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario compare path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. scenario merge
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario merge path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. sensitivity increase
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the sensitivity increase path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. sensitivity decrease
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the sensitivity decrease path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. sensitivity both directions
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the sensitivity both directions path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. non-finite scenario input
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the non-finite scenario input path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. large scenario cell cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large scenario cell cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. empty scenario
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty scenario path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. scenario undo
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario undo path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. scenario serialization
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario serialization path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. scenario migration
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the scenario migration path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. formula cache invalidation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the formula cache invalidation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. calculation cancellation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the calculation cancellation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. recalculate visible only
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recalculate visible only path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. recalculate all
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recalculate all path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. volatile formula policy
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the volatile formula policy path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. error propagation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the error propagation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. dependency cycle
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dependency cycle path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. range dependency
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the range dependency path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. cross-sheet dependency
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cross-sheet dependency path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. calculation fairness
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the calculation fairness path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. workbook unchanged by preview
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the workbook unchanged by preview path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelSlides object editing

### 01. create slide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the create slide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. duplicate slide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate slide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. delete slide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the delete slide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. reorder slide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the reorder slide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. create text object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the create text object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. create rectangle
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the create rectangle path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. create ellipse
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the create ellipse path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. select object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the select object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. multi-select
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the multi-select path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. move object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the move object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. resize object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the resize object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. rotate object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the rotate object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. duplicate object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. delete object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the delete object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. z-order forward
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the z-order forward path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. z-order backward
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the z-order backward path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. align left
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the align left path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. align center
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the align center path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. align right
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the align right path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. distribute horizontal
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the distribute horizontal path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. distribute vertical
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the distribute vertical path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. snap grid
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the snap grid path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. snap guide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the snap guide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. viewport culling
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the viewport culling path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. spatial index rebuild
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the spatial index rebuild path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. hit testing
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the hit testing path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. off-canvas guard
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the off-canvas guard path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. object text cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the object text cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. aggregate text cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the aggregate text cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. slide count cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the slide count cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. slide title edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the slide title edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. speaker notes edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the speaker notes edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. background edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the background edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. canvas dimensions
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the canvas dimensions path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. undo object move
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the undo object move path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. redo object move
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the redo object move path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. undo metadata edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the undo metadata edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. redo metadata edit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the redo metadata edit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. save presentation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save presentation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. open malformed deck
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the open malformed deck path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelSlides themes and quality

### 01. theme create
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the theme create path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. theme rename
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the theme rename path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. color token add
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the color token add path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. color token replace
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the color token replace path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. font token add
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the font token add path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. font token invalid size
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the font token invalid size path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. theme resource cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the theme resource cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. contrast ratio
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the contrast ratio path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. contrast warning
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the contrast warning path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. layout create
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the layout create path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. layout rename
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the layout rename path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. layout delete
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the layout delete path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. layout missing master
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the layout missing master path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. layout off-canvas
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the layout off-canvas path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. layout overlap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the layout overlap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. unused layout
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the unused layout path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. title placeholder
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the title placeholder path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. body placeholder
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the body placeholder path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. footer placeholder
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the footer placeholder path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. slide quality report
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the slide quality report path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. empty slide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the empty slide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. missing title
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing title path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. dense text
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dense text path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. tiny text
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the tiny text path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. missing alt text
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing alt text path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. low contrast
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the low contrast path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. off-canvas object
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the off-canvas object path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. overlap issue
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the overlap issue path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. duplicate slide content
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate slide content path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. duplicate heading
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate heading path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. missing notes
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing notes path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. long duration
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the long duration path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. reading time
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the reading time path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. rehearsal total
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the rehearsal total path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. theme migration
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the theme migration path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. theme fallback font
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the theme fallback font path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. color alpha
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the color alpha path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. layout bounds
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the layout bounds path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. report issue cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the report issue cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. quality report non-mutation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the quality report non-mutation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## StrudelSlides accessibility and presenter

### 01. reading order default
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the reading order default path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. reading order reorder
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the reading order reorder path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. duplicate reading-order id
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate reading-order id path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. missing reading-order id
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing reading-order id path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. focus order default
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the focus order default path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. focus order wrap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the focus order wrap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. focus backwards
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the focus backwards path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. decorative object excluded
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the decorative object excluded path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. image description missing
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the image description missing path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. chart description missing
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the chart description missing path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. long heading
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the long heading path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. assertive announcement
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the assertive announcement path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. slide announcement
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the slide announcement path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. invalid slide number
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the invalid slide number path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. presenter start
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter start path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. presenter pause
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter pause path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. presenter resume
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter resume path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. presenter next slide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter next slide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. presenter previous slide
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter previous slide path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. presenter timer
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter timer path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. speaker notes navigation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the speaker notes navigation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. keyboard-only control
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyboard-only control path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. screen reader announcement
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the screen reader announcement path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. presenter exit
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter exit path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. presenter window lost focus
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter window lost focus path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. presenter display change
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the presenter display change path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. loop playback
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the loop playback path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. timeline marker
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the timeline marker path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. animation track
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the animation track path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. duplicate animation track
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duplicate animation track path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. keyframe insert
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyframe insert path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. keyframe replace
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyframe replace path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. keyframe remove
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyframe remove path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. keyframe interpolation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyframe interpolation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. easing step
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the easing step path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. duration truncation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duration truncation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. duration extension guard
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the duration extension guard path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. timeline resource cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the timeline resource cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. accessibility tree validation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the accessibility tree validation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## Shared files and recovery

### 01. atomic temp write
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the atomic temp write path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. atomic replace
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the atomic replace path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. backup retention
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the backup retention path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. backup naming
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the backup naming path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. backup cleanup
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the backup cleanup path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. partial write failure
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the partial write failure path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. disk full
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the disk full path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. permission denied
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the permission denied path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. file lock
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the file lock path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. symlink handling
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the symlink handling path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. path traversal rejection
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the path traversal rejection path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. large file cap
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large file cap path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. streaming JSON save
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the streaming json save path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. JSON decode error
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the json decode error path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. unknown schema version
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the unknown schema version path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. schema migration
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the schema migration path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. recovery discovery
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recovery discovery path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. recovery restore
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recovery restore path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. recovery discard
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recovery discard path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. recovery duplicate
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recovery duplicate path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. recent file missing
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recent file missing path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. recent file rename
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recent file rename path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. external file modification
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the external file modification path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. read-only open
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the read-only open path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. save conflict
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save conflict path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. save as conflict
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save as conflict path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. temporary file cleanup
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the temporary file cleanup path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. crash during checkpoint
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the crash during checkpoint path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. recovery after restart
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the recovery after restart path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. backup corruption
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the backup corruption path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. backup selection
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the backup selection path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. file extension mismatch
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the file extension mismatch path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. export overwrite prompt
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the export overwrite prompt path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. import extension mismatch
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the import extension mismatch path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. safe filename
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the safe filename path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. unicode filename
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the unicode filename path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. long path
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the long path path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. network share
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the network share path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. removable drive
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the removable drive path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. low disk space
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the low disk space path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 41. storage diagnostic
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the storage diagnostic path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## Localization and user interface

### 01. English labels
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the english labels path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. German labels
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the german labels path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. Italian labels
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the italian labels path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. fallback missing key
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the fallback missing key path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. plural singular
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the plural singular path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. plural multiple
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the plural multiple path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. date formatting
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the date formatting path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. number formatting
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the number formatting path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. decimal separator
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the decimal separator path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. thousands separator
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the thousands separator path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. keyboard shortcut label
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyboard shortcut label path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. shortcut conflict
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the shortcut conflict path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. menu navigation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the menu navigation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. dialog focus
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dialog focus path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. tooltip translation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the tooltip translation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. error translation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the error translation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. validation message
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the validation message path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. long German label
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the long german label path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. long Italian label
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the long italian label path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. text clipping
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the text clipping path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. right-to-left fallback
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the right-to-left fallback path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. font fallback
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the font fallback path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. theme contrast
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the theme contrast path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. accent color
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the accent color path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. light theme
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the light theme path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. dark theme
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the dark theme path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. system theme
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the system theme path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. settings persistence
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the settings persistence path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. language restart policy
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the language restart policy path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. locale migration
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the locale migration path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. accessibility name
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the accessibility name path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. high contrast mode
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the high contrast mode path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. screen reader focus
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the screen reader focus path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. tab order
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the tab order path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. escape dialog
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the escape dialog path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. enter confirmation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the enter confirmation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. undo shortcut
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the undo shortcut path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. redo shortcut
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the redo shortcut path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. save shortcut
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the save shortcut path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. open shortcut
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the open shortcut path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## Build verification and packaging

### 01. cargo check workspace
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cargo check workspace path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 02. cargo test workspace
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cargo test workspace path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 03. cargo clippy workspace
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cargo clippy workspace path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 04. rustfmt check
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the rustfmt check path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 05. windows debug build
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the windows debug build path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 06. windows release build
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the windows release build path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 07. linux debug build
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the linux debug build path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 08. linux release build
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the linux release build path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 09. macOS debug build
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the macos debug build path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 10. macOS release build
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the macos release build path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 11. missing native dependency
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the missing native dependency path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 12. clean target directory
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the clean target directory path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 13. locked dependency resolution
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the locked dependency resolution path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 14. Cargo.lock generation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cargo.lock generation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 15. offline dependency cache
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the offline dependency cache path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 16. binary size report
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the binary size report path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 17. startup profile
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the startup profile path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 18. memory profile
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the memory profile path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 19. CPU idle profile
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the cpu idle profile path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 20. installer install
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the installer install path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 21. installer upgrade
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the installer upgrade path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 22. installer uninstall
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the installer uninstall path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 23. portable archive
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the portable archive path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 24. signature verification
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the signature verification path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 25. update manifest
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the update manifest path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 26. update rollback
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the update rollback path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 27. crash report privacy
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the crash report privacy path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 28. manual Actions workflow
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the manual actions workflow path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 29. Actions quota preservation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the actions quota preservation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 30. artifact retention
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the artifact retention path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 31. version metadata
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the version metadata path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 32. license bundle
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the license bundle path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 33. third-party notices
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the third-party notices path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 34. platform path validation
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the platform path validation path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 35. multi-monitor smoke test
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the multi-monitor smoke test path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 36. high DPI smoke test
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the high dpi smoke test path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 37. keyboard-only smoke test
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the keyboard-only smoke test path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 38. large document smoke test
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large document smoke test path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 39. large workbook smoke test
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large workbook smoke test path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.

### 40. large presentation smoke test
- **Arrange:** Start from a clean fixture and record the current model revision.
- **Act:** Exercise the large presentation smoke test path once through the public application operation.
- **Assert:** Verify the resulting model, visible state and dirty flag; verify unrelated objects remain unchanged.
- **Guard:** Repeat at the nearest resource boundary and confirm rejection is atomic and bounded.


## Test execution record

- Record OS, architecture, Rust toolchain, commit SHA and exact command for every run.
- Keep authored, skipped, failed and passed cases separate; a test that was not executed is not a pass.
- Capture deterministic fixture seeds and preserve failing fixtures as regression tests.
- Run model-level tests before GUI smoke tests so failures are easier to localize.
- Do not use GitHub Actions for routine local iteration while Actions quota is constrained.
