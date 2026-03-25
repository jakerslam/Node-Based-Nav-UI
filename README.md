# Node File Nav

Node File Nav is a research prototype for a topological, node-based file navigation UI. The navigation context is a focused center node (current directory), with child directories and files laid out radially and connected by edges. Clicking a child re-centers the graph; clicking a file opens it.

## Status
Early architecture and documentation only.

## Stack (Target)
- Core engine: Rust (portable, OS-grade, shared logic)
- macOS shell: SwiftUI/AppKit + Rust FFI
- Windows shell: WinUI + Rust FFI
- Linux shell: GTK or Qt + Rust FFI
- Optional background service: Rust daemon for indexing + IPC

## Goals
- Intuitive navigation for deep directory structures
- Spatial context for hierarchy
- Smooth interaction for large directories

## Repository Structure (Planned)
- `core/` Rust workspace for graph model, layout, and navigation state
- `shells/` platform-specific UI shells
- `services/` optional indexing and metadata services
- `docs/` additional design artifacts (if needed)

## Next Steps
See `TODO.md` and `SRS.md`.
