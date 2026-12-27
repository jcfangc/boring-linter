//! The declaration itself never establishes a second user.
use super::test_support_for_analyzer::{exchange, sent};
use super::*;

const FILE: &str = "file:///src/lib.rs";
const ORIGIN: Position = Position {
    line: 0,
    character: 0,
};

#[test]
fn excludes_the_declaration() {
    let mut peer = exchange([json!({"id":1,"result":[]})]);
    let target = Definition {
        uri: FILE.into(),
        position: ORIGIN,
    };
    assert!(peer.client.references(&target).unwrap().is_empty());
    let request = sent(&mut peer.wire);
    assert_eq!(request["method"], "textDocument/references");
    assert_eq!(request["params"]["context"]["includeDeclaration"], false);
    // boring:reason[51] Inspect the flushed request using the same transport that performed the lookup.
}

proptest::proptest! {
    #[test]
    fn sends_resolved_positions_without_converting_again(
        line in 0u64..10000,
        character in 0u64..10000,
    ) {
        let mut peer = exchange([json!({"id":1,"result":null})]);
        peer.client
            .references(&Definition {
                uri: FILE.into(),
                position: Position { line, character },
            })
            .unwrap();
        let params = &sent(&mut peer.wire)["params"];
        assert_eq!(params["textDocument"]["uri"], FILE);
        assert_eq!(
            params["position"],
            json!({"line":line, "character":character})
        );
    }
}
