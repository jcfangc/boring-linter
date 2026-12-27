//! Supply recorded replies and recover the exact sequence of outbound LSP frames.
use super::*;
use std::fs::File;
use std::io::Seek;

const TEST_DEADLINE: Duration = Duration::from_secs(2);
const BEFORE_REQUESTS: u64 = 0;
const PYTHON: &str = "python3";
const PEER: &str = "tests/cli/test_support_for_analyzer.py";

// The test owns a second handle to inspect writes without exposing a production buffer.
pub(in crate::rust) struct Exchange {
    pub(in crate::rust) client: Analyzer,
    pub(super) wire: File,
}

// boring:reason[50] Consume the supplied replies once and transfer each JSON value into the receiving queue.
pub(in crate::rust) fn exchange(messages: impl IntoIterator<Item = Value>) -> Exchange {
    // boring:reason[26] The standard channel gives the fixture a sender and the client a receiver.
    let (send, replies) = mpsc::channel();
    messages
        .into_iter()
        .for_each(|message| send.send(Ok(message)).unwrap());
    let wire = tempfile::tempfile().unwrap();
    let client = Analyzer {
        input: Box::new(wire.try_clone().unwrap()),
        replies,
        next_id: BEFORE_REQUESTS,
        deadline: Instant::now() + TEST_DEADLINE,
        session_end: Instant::now() + TEST_DEADLINE,
        definitions: Default::default(),
    };
    Exchange { client, wire }
}

pub(super) fn sent(wire: &mut File) -> Value {
    wire.rewind().unwrap();
    read_message(&mut BufReader::new(wire)).unwrap()
}

pub(super) fn server(count: usize) -> Process {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    Process::start(root, Command::new(PYTHON).arg(PEER).arg(count.to_string())).unwrap()
}
