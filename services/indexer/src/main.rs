use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn main() {
    println!("Node File Nav Indexer (stub)");
    println!("Protocol: docs/indexer_protocol.json");
    println!("Status: no IPC implemented yet");

    let running = Arc::new(AtomicBool::new(true));
    let signal = running.clone();

    ctrlc::set_handler(move || {
        signal.store(false, Ordering::SeqCst);
    })
    .expect("failed to set Ctrl-C handler");

    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(250));
    }

    println!("Indexer stub exiting");
}
