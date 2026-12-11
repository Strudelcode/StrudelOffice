# ADR 0001: Rust-native desktop UI

- **Status:** Proposed; prototype required
- **Date:** 2026-12-11

## Context

StrudelOffice must be implemented in Rust and must not rely on a browser shell, HTML, CSS or JavaScript. The suite needs complex editors, custom drawing, keyboard input, clipboard integration, high-DPI support and cross-platform desktop windows.

## Decision

Evaluate egui/eframe as the initial UI candidate. Build a small prototype that demonstrates:
- Native window lifecycle and menus.
- Text input, IME and clipboard behavior.
- A scrollable document canvas and spreadsheet-like grid.
- Drag-and-drop, keyboard focus and accessibility.
- High-DPI rendering and multi-window behavior.
- Windows and Linux builds.
- Printing and PDF integration feasibility.

Do not treat the framework choice as final until the prototype is reviewed.

## Consequences

A shared Rust UI layer can provide consistent components across all three applications. Complex editor-specific rendering may require dedicated widgets and rendering pipelines. Accessibility and text input must be validated early, not postponed.
