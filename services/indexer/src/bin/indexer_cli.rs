use node_file_nav_indexer::protocol::{Request, RequestEnvelope};
use std::env;
use std::io::{Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(windows)]
use std::net::TcpStream;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: indexer_cli <get|invalidate|search> <path|query> [mode]");
        std::process::exit(1);
    }

    let command = args[1].as_str();
    let payload = args[2].clone();
    let request = match command {
        "get" => Request::GetSnapshot { path: payload },
        "invalidate" => Request::Invalidate { path: payload },
        "search" => {
            let mode = args.get(3).cloned().unwrap_or_else(|| "contains".to_string());
            Request::Search { query: payload, mode }
        }
        _ => {
            eprintln!("Unknown command: {command}");
            std::process::exit(1);
        }
    };

    let envelope = RequestEnvelope {
        id: generate_id(),
        request,
    };

    let json = serde_json::to_string(&envelope).expect("serialize request");

    let response = send_request(json.as_bytes());
    match response {
        Some(line) => println!("{line}"),
        None => {
            eprintln!("No response");
            std::process::exit(1);
        }
    }
}

fn generate_id() -> String {
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("cli-{}-{}", std::process::id(), epoch)
}

fn send_request(payload: &[u8]) -> Option<String> {
    #[cfg(unix)]
    {
        let mut stream = UnixStream::connect("/tmp/node_file_nav_indexer.sock").ok()?;
        stream.write_all(payload).ok()?;
        stream.write_all(b"\n").ok()?;
        read_line(&mut stream)
    }

    #[cfg(windows)]
    {
        let mut stream = TcpStream::connect("127.0.0.1:7345").ok()?;
        stream.write_all(payload).ok()?;
        stream.write_all(b"\n").ok()?;
        read_line(&mut stream)
    }
}

fn read_line(stream: &mut impl Read) -> Option<String> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];

    loop {
        let count = stream.read(&mut tmp).ok()?;
        if count == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..count]);
        if buf.contains(&b'\n') {
            break;
        }
    }

    let line = String::from_utf8_lossy(&buf).trim().to_string();
    if line.is_empty() {
        None
    } else {
        Some(line)
    }
}
