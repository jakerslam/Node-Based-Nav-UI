mod protocol;

use protocol::{Request, Response};
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(windows)]
use std::net::{TcpListener, TcpStream};

fn main() {
    println!("Node File Nav Indexer (stub)");
    println!("Protocol: docs/indexer_protocol.json");
    println!("Status: IPC skeleton active");

    let running = Arc::new(AtomicBool::new(true));
    let signal = running.clone();

    ctrlc::set_handler(move || {
        signal.store(false, Ordering::SeqCst);
    })
    .expect("failed to set Ctrl-C handler");

    let server_running = running.clone();

    #[cfg(unix)]
    let server = thread::spawn(move || {
        run_unix_server(server_running);
    });

    #[cfg(windows)]
    let server = thread::spawn(move || {
        run_tcp_server(server_running);
    });

    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(250));
    }

    let _ = server.join();

    println!("Indexer stub exiting");
}

#[cfg(unix)]
fn run_unix_server(running: Arc<AtomicBool>) {
    use std::fs;
    use std::path::Path;

    let socket_path = "/tmp/node_file_nav_indexer.sock";
    if Path::new(socket_path).exists() {
        let _ = fs::remove_file(socket_path);
    }

    let listener = match UnixListener::bind(socket_path) {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Failed to bind unix socket: {err}");
            return;
        }
    };

    if let Err(err) = listener.set_nonblocking(true) {
        eprintln!("Failed to set nonblocking: {err}");
        return;
    }

    while running.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _addr)) => {
                handle_unix_client(stream);
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(err) => {
                eprintln!("Accept error: {err}");
                break;
            }
        }
    }

    let _ = fs::remove_file(socket_path);
}

#[cfg(unix)]
fn handle_unix_client(stream: UnixStream) {
    let reader = match stream.try_clone() {
        Ok(clone) => BufReader::new(clone),
        Err(err) => {
            eprintln!("Failed to clone stream: {err}");
            return;
        }
    };
    let mut writer = stream;

    for line in reader.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let response = handle_request(&line);
        if let Err(err) = writeln!(writer, "{response}") {
            eprintln!("Write error: {err}");
            break;
        }
    }
}

#[cfg(windows)]
fn run_tcp_server(running: Arc<AtomicBool>) {
    let listener = match TcpListener::bind("127.0.0.1:7345") {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Failed to bind TCP: {err}");
            return;
        }
    };

    if let Err(err) = listener.set_nonblocking(true) {
        eprintln!("Failed to set nonblocking: {err}");
        return;
    }

    while running.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _addr)) => {
                handle_tcp_client(stream);
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(err) => {
                eprintln!("Accept error: {err}");
                break;
            }
        }
    }
}

#[cfg(windows)]
fn handle_tcp_client(stream: TcpStream) {
    let reader = match stream.try_clone() {
        Ok(clone) => BufReader::new(clone),
        Err(err) => {
            eprintln!("Failed to clone stream: {err}");
            return;
        }
    };
    let mut writer = stream;

    for line in reader.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let response = handle_request(&line);
        if let Err(err) = writeln!(writer, "{response}") {
            eprintln!("Write error: {err}");
            break;
        }
    }
}

fn handle_request(line: &str) -> String {
    let request = match serde_json::from_str::<Request>(line) {
        Ok(request) => request,
        Err(err) => {
            let error = serde_json::json!({
                "type": "Error",
                "error": { "code": "invalid_request", "message": err.to_string() }
            });
            return error.to_string();
        }
    };

    let response = Response::not_implemented(&request);
    serde_json::to_string(&response).unwrap_or_else(|_| {
        "{\"type\":\"Error\",\"error\":{\"code\":\"serialization\",\"message\":\"failed\"}}"
            .to_string()
    })
}
