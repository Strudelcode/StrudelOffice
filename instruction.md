# StrudelOffice — Contributor and Agent Instructions

These rules are mandatory for every human contributor, coding agent and automated worker.

## 1. Mission

Build StrudelOffice as a high-quality, native, offline-first office suite in Rust. The product consists of StrudelText, StrudelSheets and StrudelSlides, supported by shared libraries and a consistent desktop experience.

The long-term goal is practical feature parity with Microsoft Word, Excel and PowerPoint for common professional, educational and personal workflows. Do not promise exact parity until it has been demonstrated and tested.

## 2. Non-negotiable technology rules

1. **Rust is the implementation language.** All application logic, data processing, document models, rendering integration, storage, commands and tests must be Rust.
2. Do not introduce TypeScript, JavaScript, Python, C#, C++, Java, Go, Kotlin, Swift or another implementation language.
3. UI must be authored in Rust using the selected Rust-native UI stack. Do not use HTML, CSS, JavaScript, WebView-based application shells or a web frontend.
4. Use Cargo workspaces and keep dependencies explicit, pinned through Cargo.lock for applications, and reviewed.
5. Prefer maintained, cross-platform Rust crates. Check their license, offline behavior, security posture and platform support before adoption.
6. No AI features, AI APIs, model runtimes, prompt systems, embeddings or AI-related network calls.
7. No mandatory accounts, telemetry, cloud services, online activation or network access.
8. The applications must remain useful with Wi-Fi disabled. Network-dependent functionality, if ever proposed, must be optional, separately documented and out of the core product.

## 3. Product and UX quality

- Build a coherent, professional desktop suite with a shared design system.
- Do not imitate Microsoft's logos, proprietary icons, exact branded artwork or protected assets. Familiar workflows and common interaction patterns are acceptable; create original StrudelOffice branding.
- Avoid generic AI-looking layouts, excessive cards, decorative gradients and unnecessary visual clutter.
- Use clear hierarchy, restrained spacing, crisp typography, consistent icons, sensible shortcuts and responsive layouts.
- Keep the document or canvas central. Toolbars should be contextual and discoverable.
- Support keyboard navigation and shortcuts; do not make important actions mouse-only.
- Never ship dead buttons, fake menus, placeholder dialogs presented as complete features, or controls that silently do nothing.
- Every user-facing feature needs loading, empty, success and error states where relevant.
- Preserve user work. Use autosave/recovery carefully, clear save status and safe handling of crashes.

## 4. Localization

- English (`en`), German (`de`) and Italian (`it`) are required.
- English is the fallback language and the initial development language.
- No user-facing string may be hard-coded directly into a view. Use the shared localization crate and stable translation keys.
- Include all three translations whenever a key is introduced.
- Format dates, numbers, currencies, units and plural forms according to the selected locale.
- The language can be changed in Settings without reinstalling. Apply changes immediately where possible.
- Do not translate file formats, keyboard shortcuts, code identifiers or established technical terms when translation would reduce clarity.

## 5. Architecture and code quality

- Shared functionality belongs in `crates/`, not duplicated across applications.
- Keep app-specific behavior in its own application crate.
- Define stable, documented interfaces between document models, commands, rendering and file-format adapters.
- Separate UI state from document data and persistence.
- Avoid giant modules. Split by domain and responsibility.
- Prefer typed errors and explicit state transitions over panics, silent fallbacks or stringly typed APIs.
- Do not use `unwrap()` or `expect()` on user-controlled input or normal runtime paths.
- Keep public APIs documented. Add tests for bug fixes and meaningful behavior.
- Do not add a dependency for a trivial helper without a clear reason.

## 6. Document integrity and file formats

- Never overwrite an original file during import or conversion without explicit user confirmation.
- Preserve unknown document parts where feasible during round-trip editing.
- Clearly report unsupported features; never silently discard important content.
- Use atomic saves or a safe temporary-file-and-rename strategy.
- Handle malformed, oversized and malicious files defensively.
- Keep format readers and writers isolated behind adapters.
- Maintain fixture files and round-trip tests for DOCX, XLSX, PPTX, ODT, ODS and ODP.
- Document known compatibility gaps in the relevant app's documentation.

## 7. Offline, privacy and security

- Do not add background network requests.
- Do not collect document contents, filenames or usage analytics.
- Do not execute macros, embedded scripts or external links automatically.
- Treat imported files, images, fonts, formulas and metadata as untrusted input.
- Enforce reasonable resource limits and avoid unbounded decompression or memory allocation.
- External links must require an explicit user action.
- Security-sensitive behavior must be covered by tests and documented.

## 8. Independent work

Workers should operate independently within clearly defined boundaries:

1. Read this file, the root specification, architecture and the relevant app documentation before coding.
2. Inspect the current repository and existing implementation before changing anything.
3. Claim or identify the task in the relevant TODO. Avoid overlapping edits.
4. Work only in the assigned app or crate unless a shared API change is agreed and documented.
5. Do not wait for step-by-step instructions when the task and acceptance criteria are clear. Make reasonable engineering decisions and record them.
6. Do not change another worker's files or rewrite shared architecture without coordination.
7. Run formatting, tests, linting and relevant compatibility checks.
8. Update documentation and all relevant task lists in the same change.
9. Report what changed, tests run, known limitations and follow-up work.
10. Never mark a task complete because code compiles if the user-facing workflow is not implemented and verified.

## 9. Required project files

Every application and every independently developed shared crate must maintain:

- `README.md` — purpose, scope, status and how to build/test.
- `changelog.md` — user-visible changes, newest first.
- `todo.md` — open tasks with priorities and acceptance criteria.
- `todo-completed.md` — completed tasks with date and verification evidence.

Use the same files at the repository root for project-wide work. Keep them current; do not delete history.

## 10. Definition of done

A task is complete only when:

- Acceptance criteria are met.
- The feature is connected to the real application workflow.
- Relevant unit, integration and regression tests pass.
- `cargo fmt --all -- --check` passes.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` passes where the workspace supports it.
- No regression is known in adjacent features.
- English, German and Italian strings are present for user-facing changes.
- Documentation, changelog and TODO files are updated.
- Offline behavior is verified for affected workflows.

If a check cannot yet run because the workspace or platform support is not ready, state that explicitly instead of claiming success.
