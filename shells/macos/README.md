# macOS Shell

SwiftUI shell that renders nodes from the Rust core via FFI.

## Build Rust Core
```
cd /Users/jay/Coding/Node\ File\ Nav/core
cargo build -p core_ffi
```

## Run (SwiftPM)
```
cd /Users/jay/Coding/Node\ File\ Nav/shells/macos
DYLD_LIBRARY_PATH=../../core/target/debug swift run
```

## Optional: Start Indexer (IPC)
```
cd /Users/jay/Coding/Node\ File\ Nav/services/indexer
cargo run
```
