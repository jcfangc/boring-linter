//! Preserve a failed language-server query and every valid candidate.
use super::test_support_for_check_shared_items::*;
use super::*;
const DOC: &str = "const FLAG:u8=1;";
const QUERY: &str = "textDocument/definition";
const TOKEN: LineColumn = LineColumn { line: 1, column: 6 };

#[test]
fn disconnection_is_not_a_missing_symbol() {
    assert!(
        source(DOC)
            .resolve(&mut scripted([]), TOKEN, QUERY)
            .is_err()
    );
}

proptest::proptest! {
    #[test]
    fn preserves_the_resolved_document(line in 0u64..500, col in 0u64..100) {
        let response = target("file:///other.rs", line, col);
        assert_eq!(
            source(DOC)
                .resolve(&mut scripted([response]), TOKEN, QUERY)
                .unwrap(),
            [Definition {
                uri: "file:///other.rs".into(),
                position: Position {
                    line,
                    character: col
                }
            }]
        );
    }
}
