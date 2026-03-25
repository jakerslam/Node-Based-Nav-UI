# Architecture

## Overview
The system is split into a portable Rust core and OS-native shells. The core owns the graph model, layout, and navigation state. Shells own filesystem integration, OS permissions, and rendering.

## Components
1. **Core Engine (Rust)**
   - Graph model (`Node`, `Edge`, `DirectorySnapshot`)
   - Layout engine (radial placement + sizing)
   - Navigation state + history stack
   - Deterministic outputs for a given input snapshot

2. **Platform Shells (Native UI)**
   - macOS: SwiftUI/AppKit
   - Windows: WinUI
   - Linux: GTK or Qt
   - Responsibilities: FS access, file watchers, open handlers, theming, accessibility

3. **Optional Indexing Service (Rust daemon)**
   - Precompute metadata and previews
   - Maintain cache for large directories
   - Communicate via IPC to shells
   - Design details: `docs/INDEXER.md`

## Data Flow
1. Shell requests directory snapshot (FS + metadata).
2. Snapshot passed to core via FFI.
3. Core returns renderable layout model (node positions + sizes + edges).
4. Shell renders model and handles input events.

## FFI Boundary
- Inputs: `DirectorySnapshot` (entries, sizes, type, path)
- Outputs: `LayoutModel` (nodes, edges, UI metadata)
- Versioned API to avoid breaking shells

## Directory Layout (Planned)
- `core/` Rust workspace
- `shells/macos/`
- `shells/windows/`
- `shells/linux/`
- `services/indexer/`
- `docs/`
