use node_file_nav_indexer::protocol::{
    DirectoryEntry, DirectorySnapshot, EntryType, Request, RequestEnvelope, Response,
    ResponseEnvelope,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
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
    let envelope = match serde_json::from_str::<RequestEnvelope>(line) {
        Ok(envelope) => envelope,
        Err(err) => {
            let error = node_file_nav_indexer::protocol::ErrorResponse {
                code: "invalid_request".to_string(),
                message: err.to_string(),
                details: None,
            };
            let response = Response::Error { error };
            let response_envelope = ResponseEnvelope {
                id: "unknown".to_string(),
                response,
            };
            return serde_json::to_string(&response_envelope).unwrap_or_else(|_| {
                "{\"id\":\"unknown\",\"type\":\"Error\",\"error\":{\"code\":\"serialization\",\"message\":\"failed\"}}"
                    .to_string()
            });
        }
    };

    let response = match handle_request_with_cache(&envelope.request) {
        Ok(response) => response,
        Err(err) => {
            let error = node_file_nav_indexer::protocol::ErrorResponse {
                code: "internal_error".to_string(),
                message: err,
                details: None,
            };
            Response::Error { error }
        }
    };
    let response_envelope = ResponseEnvelope {
        id: envelope.id,
        response,
    };
    serde_json::to_string(&response_envelope).unwrap_or_else(|_| {
        "{\"id\":\"unknown\",\"type\":\"Error\",\"error\":{\"code\":\"serialization\",\"message\":\"failed\"}}"
            .to_string()
    })
}

fn handle_request_with_cache(request: &Request) -> Result<Response, String> {
    let db_path = indexer_db_path()?;
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    ensure_schema(&conn).map_err(|e| e.to_string())?;

    match request {
        Request::GetSnapshot { path } => {
            let snapshot = snapshot_directory(path, &conn)?;
            store_snapshot(&conn, &snapshot)?;
            Ok(Response::GetSnapshot {
                ok: Some(snapshot),
                error: None,
            })
        }
        Request::Invalidate { path } => {
            invalidate_path(&conn, path)?;
            Ok(Response::Invalidate { ok: Some(true), error: None })
        }
        Request::Search { query, mode } => {
            let results = search_paths(&conn, query, mode)?;
            Ok(Response::Search { ok: Some(results), error: None })
        }
    }
}

fn indexer_db_path() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir()
        .ok_or_else(|| "no data directory available".to_string())?;
    let dir = base.join("node_file_nav");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("indexer.db"))
}

fn ensure_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        \"\"
        CREATE TABLE IF NOT EXISTS entries (
            path TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            entry_type TEXT NOT NULL,
            size_bytes INTEGER NOT NULL,
            mtime INTEGER NOT NULL,
            parent TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS directories (
            path TEXT PRIMARY KEY,
            total_size INTEGER NOT NULL DEFAULT 0,
            last_indexed INTEGER NOT NULL
        );
        \"\",
    )
    .map_err(|e| e)?;

    let _ = conn.execute(
        \"ALTER TABLE directories ADD COLUMN total_size INTEGER NOT NULL DEFAULT 0\",
        [],
    );

    Ok(())
}

fn snapshot_directory(path: &str, conn: &Connection) -> Result<DirectorySnapshot, String> {
    let mut entries: Vec<DirectoryEntry> = Vec::new();
    let read_dir = fs::read_dir(path).map_err(|e| e.to_string())?;

    for entry in read_dir {
        let entry = entry.map_err(|e| e.to_string())?;
        let metadata = entry.metadata().map_err(|e| e.to_string())?;
        let file_type = metadata.file_type();
        let entry_type = if file_type.is_dir() {
            EntryType::Directory
        } else {
            EntryType::File
        };
        let entry_path = entry.path().to_string_lossy().to_string();
        let size_bytes = if entry_type == EntryType::File {
            metadata.len()
        } else {
            lookup_directory_size(conn, &entry_path).unwrap_or(0)
        };
        let mtime = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        entries.push(DirectoryEntry {
            name: entry.file_name().to_string_lossy().to_string(),
            path: entry_path,
            entry_type,
            size_bytes,
            mtime,
        });
    }

    Ok(DirectorySnapshot {
        path: path.to_string(),
        entries,
    })
}

fn store_snapshot(conn: &Connection, snapshot: &DirectorySnapshot) -> Result<(), String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let total_size: i64 = snapshot
        .entries
        .iter()
        .map(|entry| entry.size_bytes as i64)
        .sum();
    tx.execute(
        \"INSERT OR REPLACE INTO directories (path, total_size, last_indexed) VALUES (?1, ?2, ?3)\",
        params![snapshot.path, total_size, now_epoch()],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(\"DELETE FROM entries WHERE parent = ?1\", params![snapshot.path])
        .map_err(|e| e.to_string())?;

    for entry in &snapshot.entries {
        tx.execute(
            \"INSERT OR REPLACE INTO entries (path, name, entry_type, size_bytes, mtime, parent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)\",
            params![
                entry.path,
                entry.name,
                match entry.entry_type {
                    EntryType::File => \"file\",
                    EntryType::Directory => \"directory\",
                },
                entry.size_bytes as i64,
                entry.mtime,
                snapshot.path
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

fn invalidate_path(conn: &Connection, path: &str) -> Result<(), String> {
    conn.execute(\"DELETE FROM entries WHERE parent = ?1\", params![path])
        .map_err(|e| e.to_string())?;
    conn.execute(\"DELETE FROM directories WHERE path = ?1\", params![path])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn search_paths(conn: &Connection, query: &str, mode: &str) -> Result<Vec<String>, String> {
    let like = match mode {
        \"prefix\" => format!(\"{}%\", query),
        _ => format!(\"%{}%\", query),
    };

    let mut stmt = conn
        .prepare(\"SELECT path FROM entries WHERE path LIKE ?1 ORDER BY path LIMIT 200\")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![like], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;

    let mut results = Vec::new();
    for row in rows {
        results.push(row.map_err(|e| e.to_string())?);
    }
    Ok(results)
}

fn lookup_directory_size(conn: &Connection, path: &str) -> Option<u64> {
    conn.query_row(
        \"SELECT total_size FROM directories WHERE path = ?1\",
        params![path],
        |row| row.get::<_, i64>(0),
    )
    .optional()
    .ok()
    .flatten()
    .map(|value| value.max(0) as u64)
}

fn now_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
