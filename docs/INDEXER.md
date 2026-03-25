# Indexer Daemon Design

## Purpose
Maintain a cached view of filesystem metadata so the UI can load large directories quickly and respond to changes.

## Responsibilities
- Crawl directories on demand and cache metadata.
- Maintain a lightweight size estimate for directories.
- Track change events and notify shells.
- Expose a query API for directory snapshots.

## Data Model
- `entries(path TEXT PRIMARY KEY, type TEXT, size_bytes INTEGER, mtime INTEGER, parent TEXT)`
- `directories(path TEXT PRIMARY KEY, total_size INTEGER, last_indexed INTEGER)`

## Storage
- SQLite database stored in user app data directory.
- Use write-ahead logging for concurrency.

## IPC
- macOS: XPC service
- Windows: named pipes
- Linux: DBus or UNIX domain sockets
- Protocol definition: `docs/indexer_protocol.json`

### IPC Skeleton (Current)
- Unix socket: `/tmp/node_file_nav_indexer.sock` (line-delimited JSON)
- Windows TCP: `127.0.0.1:7345` (line-delimited JSON)

## Protocol Notes
- Requests and responses include an `id` for correlation.
- Errors include `code`, `message`, and optional `details`.

## API (Sketch)
- `GetSnapshot(path) -> DirectorySnapshot`
- `Invalidate(path)`
- `Search(prefix | contains) -> [path]`

## Watchers
- Subscribe to OS file events and update cache incrementally.
- Use a debounce window per directory to avoid thrashing.

## Failure Modes
- Cache miss falls back to direct filesystem read.
- Database corruption triggers rebuild.
