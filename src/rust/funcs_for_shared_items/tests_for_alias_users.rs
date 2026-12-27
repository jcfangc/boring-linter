//! Resolver evidence distinguishes real aliases from local shadows.
use super::test_support_for_check_shared_items::*;
use super::*;
const DOC: &str = "use lib::N as Local; fn run(){let x=Local;}";
const ORIGINAL: &str = "N as";
const URI: &str = "file:///constants.rs";
const ZERO: u64 = 0;

#[test]
fn unresolved_alias_contributes_no_users() {
    let file = source(DOC);
    let original = Definition {
        uri: URI.into(),
        position: Position {
            line: ZERO,
            character: ZERO,
        },
    };
    let files = document_index(&file_uri(file.path), DOC);
    // boring:reason[24] Capture the unique users of this one imported symbol.
    let mut users = BTreeSet::new();
    alias_users(
        &files,
        &file,
        at(DOC, ORIGINAL),
        &original,
        &mut scripted([serde_json::Value::Null]),
        &mut users,
    )
    .unwrap();
    assert!(users.is_empty());
    // boring:reason[51] Inspect the caller's user set immediately after alias resolution.
}

proptest::proptest! {
    #[test]
    fn accepts_only_the_alias_or_original(resolution in 0usize..3, line in 1u64..100) {
        let file = source(DOC);
        let original = Definition {
            uri: URI.into(),
            position: Position { line, character: 0 },
        };
        let response = match resolution {
            0 => target(URI, line, 0),
            1 => target(&file_uri(file.path), 0, at(DOC, "Local").character),
            _ => target(URI, line + 1, 0),
        };
        let files = Files::from([(file_uri(file.path), source(DOC))]);
        let mut users = BTreeSet::new();
        alias_users(
            &files,
            &file,
            at(DOC, ORIGINAL),
            &original,
            &mut scripted([response]),
            &mut users,
        )
        .unwrap();
        assert_eq!(users.len(), usize::from(resolution != 2));
    }
}
