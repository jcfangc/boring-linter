//! theme: analyzer
//! The ownership and shared-item checks share one read-only LSP session per workspace.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Value, json};

const FIRST_SOURCE_LINE: usize = 1;
const QUEUE_CAPACITY: usize = 32;
const INITIAL_ID: u64 = 0;
const ID_STEP: u64 = 1;
const SESSION_LIMIT: Duration = Duration::from_secs(90);
const CACHE_LIMIT: usize = 256;
const TIME_BUDGET: Duration = Duration::from_secs(30);
const INITIALIZE: &str = "initialize";
const METHOD: &str = "method";
const STATUS: &str = "experimental/serverStatus";
const PARAMS: &str = "params";
const READY: &str = "quiescent";
const HEALTH: &str = "health";
const ERROR: &str = "error";
const UNAVAILABLE: &str = "rust-analyzer could not load the workspace";
const REFERENCES: &str = "textDocument/references";
const ID: &str = "id";
const RESULT: &str = "result";
const URI: &str = "uri";
const TARGET_URI: &str = "targetUri";
const RANGE: &str = "range";
const TARGET_SELECTION: &str = "targetSelectionRange";
const START: &str = "start";
const LINE: &str = "line";
const CHARACTER: &str = "character";
const LENGTH: &str = "Content-Length:";
const END_OF_STREAM: usize = 0;
const TIMEOUT: &str = "rust-analyzer response timed out";
const CLOSED: &str = "rust-analyzer closed its output";
const INVALID_LENGTH: &str = "invalid rust-analyzer message length";
const MAX_BYTES: usize = 16 * 1024 * 1024;
const FILL_BYTE: u8 = 0;
#[cfg(windows)]
const URI_SEPARATOR: char = '/';
const URI_PREFIX: &str = "file://";
const LITERAL_BYTES: &[u8] = b"/-._~:";

/// LSP counts lines from zero and characters in UTF-16 code units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(super) struct Position {
    pub(super) line: u64,
    pub(super) character: u64,
}

/// A symbol is identified by its document and the start of its name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Definition {
    pub(super) uri: String,
    pub(super) position: Position,
}

// boring:reason[50] LineColumn is a Copy snapshot of the syntax span.
pub(super) fn source_position(source: &str, position: proc_macro2::LineColumn) -> Position {
    let index = position.line.saturating_sub(FIRST_SOURCE_LINE);
    let line = source.lines().nth(index).unwrap_or_default();
    let character: usize = line
        .chars()
        .take(position.column)
        .map(char::len_utf16)
        .sum();
    Position {
        line: index as u64,
        character: character as u64,
    }
}

// The process owns the child until the session ends, including failed initialization.
pub(super) struct Process {
    child: Child,
    pub(super) session: Analyzer,
}

/// LSP definition and type-definition queries can differ at the same token.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Lookup {
    method: String,
    uri: String,
    position: Position,
}

// The transport can also use recorded replies without starting a language server.
pub(super) struct Analyzer {
    input: Box<dyn Write + Send>,
    replies: Receiver<io::Result<Value>>,
    next_id: u64,
    deadline: Instant,
    session_end: Instant,
    // boring:reason[24] Reuse up to 256 unique resolutions for files shared by Cargo targets in this session.
    definitions: BTreeMap<Lookup, Definition>,
}

impl Process {
    pub(super) fn start(root: &Path, command: &mut Command) -> io::Result<Self> {
        let mut child = command
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| io::Error::other(format!("could not start rust-analyzer: {error}")))?;
        let input = Box::new(child.stdin.take().unwrap());
        let mut output = BufReader::new(child.stdout.take().unwrap());
        // boring:reason[26] sync_channel returns the sending and receiving endpoints together.
        let (send, replies) = mpsc::sync_channel(QUEUE_CAPACITY);
        std::thread::spawn(move || {
            // Read one complete frame at a time so a blocked pipe cannot defeat the deadline.
            loop {
                // Forward the first I/O error before ending the reader.
                let reply = read_message(&mut output);
                let failed = reply.is_err();
                // boring:reason[25] Either a failed frame or a disconnected receiver ends this blocking read loop.
                if send.send(reply).is_err() || failed {
                    // Never retry a closed pipe.
                    break;
                }
            }
        });
        let mut process = Self {
            child,
            session: Analyzer {
                input,
                replies,
                next_id: INITIAL_ID,
                deadline: Instant::now() + TIME_BUDGET,
                session_end: Instant::now() + SESSION_LIMIT,
                // boring:reason[24] One bounded table serves repeated helper-module lookups across this workspace only.
                definitions: BTreeMap::new(),
            },
        };
        process.session.initialize(root)?;
        Ok(process)
        // boring:reason[51] Transfer both pipes into the live session before its handshake. No process escapes before readiness.
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // A server may already have exited. Reap it even if termination failed.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Analyzer {
    fn initialize(&mut self, root: &Path) -> io::Result<()> {
        self.request(
            INITIALIZE,
            &json!({
                "rootUri": file_uri(root),
                "capabilities": {"experimental": {"serverStatusNotification": true}},
                "initializationOptions": {
                    "checkOnSave": false,
                    "cachePriming": {"enable": false}
                }
            }),
        )?;
        self.send(&json!({"jsonrpc": "2.0", "method": "initialized", "params": {}}))?;
        // The server may request configuration before workspace indexing completes.
        let status = loop {
            // Only quiescent status carries the final workspace health.
            let reply = self.receive()?;
            // boring:reason[25] Readiness is an asynchronous notification interleaved with server requests.
            if reply[METHOD] == STATUS && reply[PARAMS][READY] == true {
                // Stop waiting as soon as the server declares indexing complete.
                break reply;
            }
            self.answer_request(&reply)?;
        };
        // Failed workspace loading can make all ownership lookups appear empty.
        if status[PARAMS][HEALTH] == ERROR {
            // Surface the server's failure to the caller.
            return Err(io::Error::other(UNAVAILABLE));
        }
        Ok(())
    }

    pub(super) fn definition(
        &mut self,
        path: &Path,
        source: &str,
        // boring:reason[50] proc_macro2 provides a Copy line and column for each path segment.
        position: proc_macro2::LineColumn,
        method: &str,
    ) -> io::Result<Vec<Definition>> {
        let key = Lookup {
            method: method.to_owned(),
            uri: file_uri(path),
            position: source_position(source, position),
        };
        // Multiple integration targets often import the same helper module.
        if let Some(hit) = self.definitions.get(&key) {
            // The caller can sort and filter its own candidate list.
            // boring:reason[24] Return one owned candidate for the caller’s in-place filtering without mutating the cached definition.
            return Ok(vec![hit.clone()]);
        }
        let candidates = self.locations(
            method,
            &json!({
                "textDocument": {"uri": key.uri},
                "position": key.position
            }),
        )?;
        // Retry unresolved or ambiguous names on later visits instead of freezing uncertainty.
        if let [resolved] = candidates.as_slice() {
            // Bound memory independently of the number of workspace targets.
            if self.definitions.len() >= CACHE_LIMIT {
                // Start a fresh window before admitting a new group of target lookups.
                self.definitions.clear();
            }
            self.definitions.insert(key, resolved.clone());
        }
        Ok(candidates)
    }

    pub(super) fn references(&mut self, definition: &Definition) -> io::Result<Vec<Definition>> {
        self.locations(
            REFERENCES,
            &json!({
                "textDocument": {"uri": definition.uri},
                "position": definition.position,
                "context": {"includeDeclaration": false}
            }),
        )
    }

    fn locations(&mut self, method: &str, params: &Value) -> io::Result<Vec<Definition>> {
        let result = self.request(method, params)?;
        // Definitions can be a single location, a list of links, or null.
        let locations = match &result {
            // Preserve all candidates, including ambiguous resolutions.
            Value::Array(items) => items.as_slice(),
            // Borrow the single result without wrapping it in another allocation.
            Value::Object(_) => std::slice::from_ref(&result),
            // Unresolved names have no source position.
            _ => &[],
        };
        // boring:reason[24] Retain all candidates for ambiguity checks after the bounded LSP frame is released.
        Ok(locations
            .iter()
            .filter_map(|location| {
                // LocationLink points to the selected identifier inside a wider target range.
                let uri = location[URI]
                    .as_str()
                    .or_else(|| location[TARGET_URI].as_str())?;
                let start = location[RANGE][START]
                    .as_object()
                    .or_else(|| location[TARGET_SELECTION][START].as_object())?;
                let position = Position {
                    line: start.get(LINE)?.as_u64()?,
                    character: start.get(CHARACTER)?.as_u64()?,
                };
                Some(Definition {
                    uri: uri.to_owned(),
                    position,
                })
            })
            .collect())
    }

    fn request(&mut self, method: &str, params: &Value) -> io::Result<Value> {
        // Only starting a new query advances its deadline. Notifications cannot keep a stalled request alive.
        self.deadline = self.session_end.min(Instant::now() + TIME_BUDGET);
        self.next_id += ID_STEP;
        let id = self.next_id;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        // Bidirectional requests may use the same numeric identifier.
        let mut reply = loop {
            // Method-bearing messages belong to the server's request stream.
            let message = self.receive()?;
            // boring:reason[25] The awaited response can arrive between unrelated notifications or requests.
            if message[ID] == id && message.get(METHOD).is_none() {
                // Process the matching response outside the receive loop.
                break message;
            }
            self.answer_request(&message)?;
        };
        // Return server failures to the rule instead of treating them as unresolved symbols.
        if let Some(error) = reply.get(ERROR) {
            // Include the method to distinguish failed definition and reference lookups.
            return Err(io::Error::other(format!("{method}: {error}")));
        }
        Ok(reply[RESULT].take())
        // boring:reason[51] Move the payload out of the matched envelope after checking its error field, avoiding a deep JSON copy.
    }

    fn answer_request(&mut self, message: &Value) -> io::Result<()> {
        // Notifications have no ID and must not generate a response.
        if message.get(METHOD).is_some()
            && let Some(id) = message.get(ID)
        {
            // The read-only client supplies no additional configuration.
            self.send(&json!({"jsonrpc": "2.0", "id": id, "result": null}))?;
        }
        Ok(())
    }

    fn send(&mut self, message: &Value) -> io::Result<()> {
        let bytes = serde_json::to_vec(message)?;
        write!(self.input, "Content-Length: {}\r\n\r\n", bytes.len())?;
        self.input.write_all(&bytes)?;
        self.input.flush()
    }

    fn receive(&self) -> io::Result<Value> {
        // An already queued notification must not defeat the time limit.
        let remaining = self
            .deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, TIMEOUT))?;
        self.replies
            .recv_timeout(remaining)
            .map_err(|error| io::Error::other(format!("rust-analyzer response: {error}")))?
    }
}

fn read_message(output: &mut impl BufRead) -> io::Result<Value> {
    let length = {
        // Reuse a single line buffer until the header terminator.
        let mut length = None;
        let mut header = String::new();
        // Read exactly to the empty line so the next byte belongs to the JSON payload.
        loop {
            // Discard previous header contents without losing the allocation.
            header.clear();
            // boring:reason[25] EOF before a complete header must terminate the protocol reader immediately.
            if output.read_line(&mut header)? == END_OF_STREAM {
                // Distinguish a closed pipe from a malformed length.
                return Err(io::Error::other(CLOSED));
            }
            // boring:reason[25] The blank line marks the transition to the byte-counted body.
            if header.trim().is_empty() {
                // Validate the final length before allocating body storage.
                break length;
            }
            // boring:reason[25] Optional headers may precede or follow the length field.
            if let Some(value) = header.strip_prefix(LENGTH) {
                // Parsing failure deliberately leaves the length invalid.
                length = value.trim().parse().ok();
            }
        }
    }; // boring:reason[51] Header state spans only the lines before the first blank separator.
    let length = length
        .filter(|length| *length <= MAX_BYTES)
        .ok_or_else(|| io::Error::other(INVALID_LENGTH))?;
    // boring:reason[24] Read one exact JSON frame, capped at 16 MiB, without consuming the next message.
    let mut bytes = vec![FILL_BYTE; length];
    output.read_exact(&mut bytes)?;
    serde_json::from_slice(&bytes).map_err(io::Error::other)
    // boring:reason[51] The frame buffer must remain writable until read_exact has filled it for the parser.
}

pub(super) fn file_uri(path: &Path) -> String {
    use std::fmt::Write;
    let mut uri = String::from(URI_PREFIX);
    // Windows drive paths require an absolute URI and forward slash separators.
    #[cfg(windows)]
    let portable = path
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, &URI_SEPARATOR.to_string());
    #[cfg(windows)]
    let path = Path::new(&portable);
    // On Windows the URI must start with a slash even for drive paths.
    #[cfg(windows)]
    // Only drive-qualified paths need an additional leading separator.
    if path.has_root() && !portable.starts_with(URI_SEPARATOR) {
        // A drive letter follows the authority separator.
        uri.push(URI_SEPARATOR);
    }
    path.as_os_str()
        .as_encoded_bytes()
        .iter()
        .for_each(|&byte| {
            // Leave URI separators and unreserved ASCII intact.
            if byte.is_ascii_alphanumeric() || LITERAL_BYTES.contains(&byte) {
                // Allowed bytes map directly to one ASCII character.
                uri.push(char::from(byte));
            } else {
                // Encode each UTF-8 byte independently, including literal percent signs.
                write!(uri, "%{byte:02X}").unwrap();
            }
        });
    uri
    // boring:reason[51] Append to one URI buffer until every path byte has been encoded.
}

#[cfg(test)]
pub(super) mod test_support_for_analyzer;
#[cfg(test)]
mod tests_for_answer_request;
#[cfg(test)]
mod tests_for_definition;
#[cfg(test)]
mod tests_for_drop;
#[cfg(test)]
mod tests_for_file_uri;
#[cfg(test)]
mod tests_for_initialize;
#[cfg(test)]
mod tests_for_locations;
#[cfg(test)]
mod tests_for_read_message;
#[cfg(test)]
mod tests_for_receive;
#[cfg(test)]
mod tests_for_references;
#[cfg(test)]
mod tests_for_request;
#[cfg(test)]
mod tests_for_send;
#[cfg(test)]
mod tests_for_source_position;
#[cfg(test)]
mod tests_for_start;
