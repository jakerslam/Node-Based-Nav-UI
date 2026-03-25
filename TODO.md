# TODO

## Architecture + Scaffolding
- Add tests for indexer cache

## Prototype Shell (macOS first)
- Local filesystem adapter + metadata collection
- File open handler

## UX + Interaction
- Back control inside center node
- Hover/click affordances and selection state
- Zoom/pan (if needed)

## Systems
- Prototype indexer daemon (optional)
- Optional indexer daemon design

## Docs
- Add initial decisions in `DECISIONS.md`

## Completed
- Create Rust workspace in `core/` with layout engine skeleton
- Define FFI boundary types (`DirectorySnapshot`, `LayoutModel`)
- Add test fixtures for layout determinism
- SwiftUI canvas with placeholder center node
- Wire FFI boundary into macOS shell
- Basic node rendering from layout model
- Local filesystem adapter + metadata collection
- File open handler
- Add layout parameter tuning config (min/max radius, spacing)
- Add snapshot validation rules
- Add file watcher integration for live updates
- Improve directory size estimation using metadata
- Expose layout config via UI controls
- Add background indexing daemon design document
- Add IPC protocol definition for indexer
- Add request IDs and structured errors to IPC
- Add indexer CLI client
- Use indexer cache for directory size estimates
- Persist layout controls between launches
- Add min node gap control
- Add collision-aware label placement
- Add indexer daemon stub
- Add IPC skeleton for indexer stub
- Add label truncation + hover reveal
- Prevent label overlap with nodes
- Implement indexer GetSnapshot handler with sqlite cache
- Add zoom/pan with inertia
- Wire macOS shell to indexer IPC
