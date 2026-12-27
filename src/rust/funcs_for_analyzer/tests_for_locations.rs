//! LSP LocationLink addresses the name inside a wider target range.
use super::test_support_for_analyzer::exchange;
use super::*;

const LOOKUP: &str = "textDocument/definition";

#[test]
fn selection_beats_enclosing_item() {
    let reply = json!({"id":1,"result":{"targetUri":"file:///lib.rs","targetRange":{"start":{"line":1,"character":0}},"targetSelectionRange":{"start":{"line":3,"character":5}}}});
    let results = exchange([reply])
        .client
        .locations(LOOKUP, &Value::Null)
        .unwrap();
    assert_eq!(
        results,
        [Definition {
            uri: "file:///lib.rs".into(),
            position: Position {
                line: 3,
                character: 5
            }
        }]
    );
}

proptest::proptest! {
    #[test]
    fn candidate_order_and_duplicates_survive(
        lines in proptest::collection::vec(0u64..50, 0..16),
    ) {
        let results:Vec<_> = lines.iter().map(|line| json!({"uri":"file:///lib.rs","range":{"start":{"line":line,"character":7}}})).collect();
        let found = exchange([json!({"id":1,"result":results})])
            .client
            .locations(LOOKUP, &Value::Null)
            .unwrap();
        assert!(found.iter().map(|def| def.position.line).eq(lines));
    }
}
