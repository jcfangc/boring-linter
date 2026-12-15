//! Read-only LSP queries used to resolve source links and implementation owners.

use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Definition {
    pub(super) uri: String,
    pub(super) line: u64,
    pub(super) character: u64,
}

pub(super) fn source_position(source: &str, position: proc_macro2::LineColumn) -> (u64, u64) {
    let line = source.lines().nth(position.line - 1).unwrap_or_default();
    let character: usize = line
        .chars()
        .take(position.column)
        .map(char::len_utf16)
        .sum();
    ((position.line - 1) as u64, character as u64)
}

pub(super) struct Analyzer {
    child: Child,
    input: ChildStdin,
    replies: Receiver<io::Result<Value>>,
    next_id: u64,
    deadline: Instant,
}

impl Analyzer {
    pub(super) fn start(root: &Path) -> io::Result<Self> {
        let mut child = Command::new("rust-analyzer")
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| io::Error::other(format!("could not start rust-analyzer: {error}")))?;
        let input = child.stdin.take().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let (send, replies) = mpsc::sync_channel(32);
        std::thread::spawn(move || {
            loop {
                let reply = read_message(&mut output);
                let failed = reply.is_err();
                if send.send(reply).is_err() || failed {
                    break;
                }
            }
        });
        let mut analyzer = Self {
            child,
            input,
            replies,
            next_id: 0,
            deadline: Instant::now() + Duration::from_secs(30),
        };
        analyzer.request(
            "initialize",
            json!({
                "rootUri": file_uri(root),
                "capabilities": {"experimental": {"serverStatusNotification": true}},
                "initializationOptions": {
                    "checkOnSave": false,
                    "cachePriming": {"enable": false}
                }
            }),
        )?;
        analyzer.send(json!({"jsonrpc": "2.0", "method": "initialized", "params": {}}))?;
        loop {
            let reply = analyzer.receive()?;
            if reply["method"] == "experimental/serverStatus"
                && reply["params"]["quiescent"] == true
            {
                if reply["params"]["health"] == "error" {
                    return Err(io::Error::other(
                        "rust-analyzer could not load the workspace",
                    ));
                }
                break;
            }
            analyzer.answer_request(&reply)?;
        }
        Ok(analyzer)
    }

    pub(super) fn definition(
        &mut self,
        path: &Path,
        source: &str,
        position: proc_macro2::LineColumn,
        method: &str,
    ) -> io::Result<Vec<Definition>> {
        let (line, character) = source_position(source, position);
        self.locations(
            method,
            json!({
                "textDocument": {"uri": file_uri(path)},
                "position": {"line": line, "character": character}
            }),
        )
    }

    pub(super) fn references(&mut self, definition: &Definition) -> io::Result<Vec<Definition>> {
        self.locations(
            "textDocument/references",
            json!({
                "textDocument": {"uri": definition.uri},
                "position": {"line": definition.line, "character": definition.character},
                "context": {"includeDeclaration": false}
            }),
        )
    }

    fn locations(&mut self, method: &str, params: Value) -> io::Result<Vec<Definition>> {
        let result = self.request(method, params)?;
        let locations = match &result {
            Value::Array(items) => items.as_slice(),
            Value::Object(_) => std::slice::from_ref(&result),
            _ => &[],
        };
        Ok(locations
            .iter()
            .filter_map(|location| {
                let uri = location["uri"]
                    .as_str()
                    .or_else(|| location["targetUri"].as_str())?;
                let position = location["range"]["start"]
                    .as_object()
                    .or_else(|| location["targetSelectionRange"]["start"].as_object())?;
                Some(Definition {
                    uri: uri.to_owned(),
                    line: position.get("line")?.as_u64()?,
                    character: position.get("character")?.as_u64()?,
                })
            })
            .collect())
    }

    fn request(&mut self, method: &str, params: Value) -> io::Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        loop {
            let message = self.receive()?;
            if message["id"] == id && message.get("method").is_none() {
                if let Some(error) = message.get("error") {
                    return Err(io::Error::other(format!("{method}: {error}")));
                }
                return Ok(message["result"].clone());
            }
            self.answer_request(&message)?;
        }
    }

    fn answer_request(&mut self, message: &Value) -> io::Result<()> {
        if message.get("method").is_some()
            && let Some(id) = message.get("id")
        {
            self.send(json!({"jsonrpc": "2.0", "id": id, "result": null}))?;
        }
        Ok(())
    }

    fn send(&mut self, message: Value) -> io::Result<()> {
        let bytes = serde_json::to_vec(&message)?;
        write!(self.input, "Content-Length: {}\r\n\r\n", bytes.len())?;
        self.input.write_all(&bytes)?;
        self.input.flush()
    }

    fn receive(&self) -> io::Result<Value> {
        self.replies
            .recv_timeout(self.deadline.saturating_duration_since(Instant::now()))
            .map_err(|error| io::Error::other(format!("rust-analyzer response: {error}")))?
    }
}

impl Drop for Analyzer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn read_message(output: &mut impl BufRead) -> io::Result<Value> {
    let mut length = None;
    loop {
        let mut header = String::new();
        if output.read_line(&mut header)? == 0 {
            return Err(io::Error::other("rust-analyzer closed its output"));
        }
        if header.trim().is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("Content-Length:") {
            length = value.trim().parse().ok();
        }
    }
    let length = length
        .filter(|length| *length <= 16 * 1024 * 1024)
        .ok_or_else(|| io::Error::other("invalid rust-analyzer message length"))?;
    let mut bytes = vec![0; length];
    output.read_exact(&mut bytes)?;
    serde_json::from_slice(&bytes).map_err(io::Error::other)
}

pub(super) fn file_uri(path: &Path) -> String {
    use std::fmt::Write;
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~:".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            write!(uri, "%{byte:02X}").unwrap();
        }
    }
    uri
}
