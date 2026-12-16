# StrudelOffice — file-format interoperability plan

Native StrudelOffice files remain the canonical editable representation. Importers must be defensive, bounded and explicit about unsupported features. Exporters must not silently claim fidelity they cannot provide. Every format below is a planned compatibility contract, not an implemented feature claim.


## TXT and Markdown

### 01. UTF-8 decode
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. UTF-8 BOM
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. LF line endings
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. CRLF line endings
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. CR-only input
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Unicode normalization
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Empty file
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Trailing newline
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. No trailing newline
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Large file guard
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Markdown headings
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Markdown emphasis
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Markdown lists
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Markdown links
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Markdown code fences
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Markdown tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Escaped HTML
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Unsupported Markdown notice
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Round-trip text
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Unknown extension
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## HTML

### 01. Escaped text nodes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Escaped attributes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Script stripping
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Style stripping policy
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Image alt text
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Heading mapping
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Paragraph mapping
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. List nesting
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Table rows
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Table cells
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Links
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Relative URLs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. External URLs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Unsupported embedded objects
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Malformed tags
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Unclosed tags
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Unicode entities
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Numeric entities
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Large DOM-like input
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Safe export
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## DOCX

### 01. Package ZIP validation
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Content types
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Document relationships
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Paragraphs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Runs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Run properties
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Paragraph styles
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Heading styles
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Table cells
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Images
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Image relationships
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Alt text
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Hyperlinks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Headers
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Footers
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Page breaks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Sections
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Footnotes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Endnotes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 21. Comments
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 22. Track changes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 23. Numbering
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 24. Bullets
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 25. Fields
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 26. Bookmarks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 27. TOC fields
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 28. Embedded fonts policy
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 29. Unsupported feature report
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 30. Round-trip fidelity
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## CSV

### 01. Comma delimiter
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Semicolon delimiter
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Tab delimiter
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Quoted commas
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Quoted semicolons
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Escaped quotes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Quoted newlines
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Empty cells
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Trailing empty cell
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Ragged rows
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Duplicate headers
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. UTF-8 BOM
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Locale decimals
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Leading zeros
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Date-like text
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Formula-looking text
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Import preview
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Column remap
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Row limit
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Byte limit
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## XLSX

### 01. ZIP bomb guard
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Workbook relationships
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Shared strings
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Inline strings
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Cell references
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Sparse rows
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Styles
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Number formats
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Dates
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Boolean values
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Formulas
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Cached values
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Formula errors
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Multiple sheets
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Hidden sheets
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Merged cells
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Column widths
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Row heights
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Named ranges
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 21. Filters
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 22. Conditional formats
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 23. Charts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 24. Images
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 25. Hyperlinks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 26. Data validation
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 27. External links
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 28. Unsupported feature report
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 29. Save round trip
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 30. Large workbook limits
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## ODS

### 01. Package manifest
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Content XML
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Styles XML
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Spreadsheet tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Repeated rows
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Repeated columns
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Cell value types
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Formula syntax
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Date values
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Currency values
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Named ranges
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Multiple sheets
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Hidden sheets
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Merged cells
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Column styles
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Row styles
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Charts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Images
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Hyperlinks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Filters
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 21. Data validation
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 22. External references
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 23. Unsupported feature report
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 24. Save round trip
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 25. Large document limits
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## PDF export

### 01. Page size
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Margins
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Page breaks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Text shaping
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Unicode fonts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Font embedding
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Image placement
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Vector shapes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Links
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Headers
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Footers
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Page numbers
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Long paragraphs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Widow control
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Orphan control
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Color profile
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Transparency
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Metadata
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Document title
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 21. Tagged PDF
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 22. Bookmarks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 23. Page count
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 24. Large document memory
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 25. Export cancellation
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 26. Atomic output
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 27. Password-protected input policy
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 28. Malformed input policy
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 29. Print preview parity
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 30. Visual regression
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## PPTX

### 01. Package validation
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Slide list
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Slide size
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Slide master
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Layouts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Text runs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Paragraph alignment
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Bullets
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Shapes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Geometry
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Fill
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Stroke
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Transparency
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Images
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Image relationships
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Alt text
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Charts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Speaker notes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Transitions
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 21. Animations
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 22. Hyperlinks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 23. Embedded media
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 24. Fonts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 25. Theme tokens
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 26. Slide numbering
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 27. Unsupported feature report
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 28. Save round trip
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 29. Large deck limits
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 30. Visual regression
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## ODP

### 01. Package manifest
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Presentation content
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Styles
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Master pages
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Layouts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Slide order
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Text boxes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Paragraph styles
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Shapes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Images
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Alt text
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Charts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Notes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Transitions
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Animations
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Hyperlinks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Page dimensions
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Fonts
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Theme mapping
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 21. Unsupported feature report
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 22. Save round trip
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 23. Large deck limits
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 24. Visual regression
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## RTF

### 01. Header validation
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Code page
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Unicode escapes
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Paragraphs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Runs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Bold
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Italic
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Underline
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Font table
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Color table
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Lists
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Tables
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Images
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Hyperlinks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Page breaks
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Sections
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Malformed groups
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Nested groups
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Escaped braces
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Large input limits
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## Native Strudel formats

### 01. Schema version
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 02. Application identity
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 03. Document identity
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 04. Stable IDs
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 05. Settings separation
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 06. Atomic save
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 07. Streaming serialize
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 08. Streaming decode
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 09. Resource limits
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 10. Unknown fields
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 11. Unknown enum values
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 12. Migration chain
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 13. Backup retention
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 14. Recovery marker
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 15. Checksum policy
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 16. Corrupt file report
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 17. Future version rejection
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 18. Compatibility fixtures
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 19. Round-trip tests
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.

### 20. Fuzz tests
- **Input rule:** Parse only the minimum structure required for this feature and reject malformed or oversized input early.
- **Mapping rule:** Preserve the closest native semantic equivalent; retain unsupported source details only when safe and bounded.
- **User feedback:** Explain losses or unsupported constructs before destructive conversion or overwrite.
- **Verification:** Keep a fixture, round-trip test and visual or semantic comparison for this behavior.


## Interoperability release gates

- No format is advertised as supported until its importer/exporter is implemented and tested.
- A preview must not modify the active workbook, document or presentation.
- Import must stage changes and apply them atomically after validation.
- Export must write to a temporary sibling file and replace the target only after success.
- Round-trip tests must distinguish semantic fidelity from pixel-perfect fidelity.
- Formula engines must report unsupported functions and external references rather than silently changing their meaning.
- Document import must preserve plain text when rich formatting is unsupported.
- Presentation import must preserve slide order and speaker notes whenever the source structure permits.
- Spreadsheet import must preserve leading zeroes when a source cell is text.
