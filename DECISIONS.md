# Decisions

Record architectural decisions here using a short, dated format.

## Template
- Date: YYYY-MM-DD
- Decision: <short title>
- Context: <why>
- Decision: <what>
- Consequences: <tradeoffs>

## Decisions
- Date: 2026-03-24
- Decision: Native OS architecture with Rust core + platform shells
- Context: Long-term OS integration requires portability and native UX.
- Decision: Rust core engine with SwiftUI/WinUI/GTK shells and FFI boundary.
- Consequences: Higher initial complexity, but sustainable and scalable.
