use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryType {
    File,
    Directory,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
    pub entry_type: EntryType,
    pub size_bytes: u64,
    pub mtime: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectorySnapshot {
    pub path: String,
    pub entries: Vec<DirectoryEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Request {
    GetSnapshot { path: String },
    Invalidate { path: String },
    Search { query: String, mode: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RequestEnvelope {
    pub id: String,
    #[serde(flatten)]
    pub request: Request,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Response {
    GetSnapshot { ok: Option<DirectorySnapshot>, error: Option<ErrorResponse> },
    Invalidate { ok: Option<bool>, error: Option<ErrorResponse> },
    Search { ok: Option<Vec<String>>, error: Option<ErrorResponse> },
    Error { error: ErrorResponse },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseEnvelope {
    pub id: String,
    #[serde(flatten)]
    pub response: Response,
}
