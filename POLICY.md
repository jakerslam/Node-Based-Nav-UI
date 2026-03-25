# Policy

This document defines non-negotiable rules for the project to prevent architectural drift.

## Language + Stack
- Core engine MUST be written in Rust.
- Platform shells MUST be native:
  - macOS: SwiftUI/AppKit
  - Windows: WinUI (or WPF if required for OS integration)
  - Linux: GTK or Qt
- Embedded JS runtimes (Electron, WebView) are NOT permitted for production OS integration. They may only be used for short-lived prototyping in a separate experimental branch.

## Architecture
- Core logic (graph model, layout, navigation state, sizing, spacing) MUST live in the Rust core.
- OS-specific filesystem access, open handlers, permissions, and theming MUST live in the platform shell.
- All cross-layer communication MUST use a stable FFI boundary with versioned APIs.
- Rendering must be deterministic given the same inputs.

## Performance + Reliability
- Layout should complete within 16ms for typical directories.
- UI must remain responsive for directories with hundreds of children.
- File watcher integration is required for correctness.

## Documentation Discipline
- Update `SRS.md` when core behavior changes.
- Update `ARCHITECTURE.md` when module boundaries change.
- Update `TODO.md` when milestones shift.

## Branching + Experimentation
- Experimental UI work must live under `experiments/` or separate branches.
- Production code must follow the approved stack and architecture.

## Governance
- Any deviation from this policy requires an explicit decision recorded in `DECISIONS.md`.
