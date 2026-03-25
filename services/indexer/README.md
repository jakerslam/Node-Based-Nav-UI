# Indexer Daemon (Stub)

This is a placeholder for the background indexing service. It currently runs as a stub and exits on Ctrl-C.

## IPC (Stub)
- macOS/Linux: Unix socket at `/tmp/node_file_nav_indexer.sock` (line-delimited JSON)
- Windows: TCP `127.0.0.1:7345` (line-delimited JSON)

## Run
```
cd /Users/jay/Coding/Node\ File\ Nav/services/indexer
cargo run
```

## CLI Client
```
cd /Users/jay/Coding/Node\ File\ Nav/services/indexer
cargo run --bin indexer_cli -- get /Users/jay
cargo run --bin indexer_cli -- search Node prefix
```
