//! Definition queries identify the exact source token in the requested file.
use super::test_support_for_analyzer::{exchange, sent};
use super::*;
use proc_macro2::LineColumn;

const PATH: &str = "/a b/lib.rs";
const SOURCE: &str = "😀x";
const LOOKUP: &str = "textDocument/typeDefinition";
const START_OF_NAME: LineColumn = LineColumn { line: 1, column: 1 };

#[test]
fn type_queries_use_encoded_documents() {
    let mut peer = exchange([json!({"id":1,"result":null})]);
    assert!(
        peer.client
            .definition(Path::new(PATH), SOURCE, START_OF_NAME, LOOKUP)
            .unwrap()
            .is_empty()
    );
    let request = sent(&mut peer.wire);
    assert_eq!(request["method"], LOOKUP);
    assert_eq!(
        request["params"]["textDocument"]["uri"],
        "file:///a%20b/lib.rs"
    );
    assert_eq!(
        request["params"]["position"],
        json!({"line":0,"character":2})
    );
    // boring:reason[51] Rewind the request only after the client has flushed its encoded position.
}

proptest::proptest! {
    #[test]
    fn sends_the_token_offset_in_utf16(prefix in "[a-z😀中]{0,20}") {
        let mut peer = exchange([json!({"id":1,"result":[]})]);
        peer.client
            .definition(
                Path::new(PATH),
                &prefix,
                LineColumn {
                    line: 1,
                    column: prefix.chars().count(),
                },
                LOOKUP,
            )
            .unwrap();
        assert_eq!(
            sent(&mut peer.wire)["params"]["position"]["character"],
            prefix.encode_utf16().count()
        );
    }
}

#[test]
fn repeated_target_uses_one_resolution_per_method() {
    const OTHER: &str = "textDocument/definition";
    let mut peer = exchange([
        json!({"id":1,"result":{"uri":"file:///first.rs","range":{"start":{"line":0,"character":2}}}}),
        json!({"id":2,"result":{"uri":"file:///other.rs","range":{"start":{"line":3,"character":1}}}}),
    ]);
    let mut lookup = |method| {
        // Hold the document and token fixed while changing only the LSP method.
        peer.client
            .definition(Path::new(PATH), SOURCE, START_OF_NAME, method)
            .unwrap()
    };
    let first = lookup(LOOKUP);
    assert_eq!(lookup(LOOKUP), first);
    assert_ne!(lookup(OTHER), first);
    // boring:reason[51] Only sequential queries on the same client can detect a repeated wire request.
}

proptest::proptest! {
    #[test]
    fn unresolved_and_ambiguous_results_are_retried(count in 0usize..8, offset in 1usize..32) {
        proptest::prop_assume!(count!=1);
        let candidate=json!({"uri":"file:///found.rs","range":{"start":{"line":1,"character":0}}});
        let mut peer=exchange([
            json!({"id":1,"result":vec![candidate.clone();count]}),
            json!({"id":2,"result":candidate}),
            json!({"id":3,"result":null}),
        ]);
        let source="x".repeat(offset+2);
        let mut query=|column|peer.client.definition(Path::new(PATH),&source,LineColumn{line:1,column},LOOKUP).unwrap();
        proptest::prop_assert_eq!(query(0).len(),count);
        proptest::prop_assert_eq!(query(0).len(),1);
        proptest::prop_assert_eq!(query(0).len(),1);
        proptest::prop_assert!(query(offset).is_empty());
    }
}

#[test]
fn cache_remains_bounded_and_reloads_evicted_entries() {
    const CAPACITY: usize = 256;
    const FIRST: usize = 0;
    const EXTRA: usize = 2;
    const CHAR: &str = "x";
    const FIRST_ID: usize = 1;
    let replies = (FIRST_ID..=CAPACITY + EXTRA).map(|id| {
        // Distinct response lines identify which request produced each answer.
        json!({"id":id,"result":{"uri":"file:///a.rs","range":{"start":{"line":id,"character":0}}}})
    });
    let source = CHAR.repeat(CAPACITY + EXTRA);
    let mut peer = exchange(replies);
    // Fill one complete window and then cross the bound by one token.
    (FIRST..=CAPACITY).for_each(|column| {
        // Each token produces a distinct query in the same document.
        let at = LineColumn {
            line: START_OF_NAME.line,
            column,
        };
        peer.client
            .definition(Path::new(PATH), &source, at, LOOKUP)
            .unwrap();
        let client = &peer.client;
        assert!(client.definitions.len() <= CAPACITY);
    });
    let at = LineColumn {
        line: START_OF_NAME.line,
        column: FIRST,
    };
    let answer = peer
        .client
        .definition(Path::new(PATH), &source, at, LOOKUP)
        .unwrap();
    assert_eq!(answer[0].position.line, (CAPACITY + EXTRA) as u64);
    // boring:reason[51] All lookups must share a session through the final read of the evicted token.
}
