use super::literal_diagnostic;
use std::path::Path;
const RULE: &str = "RUST_MAGIC_LITERAL";
const FILE: &str = "src/lib.rs";
const FIRST: usize = 1;
const KIND: &str = "integer";
#[test]
fn identifies_literal_kind() {
    let diagnostic = literal_diagnostic(Path::new(FILE), RULE, FIRST, KIND);
    assert!(diagnostic.cause.contains(KIND));
    assert!(diagnostic.exemption_reason.is_none());
}
proptest::proptest! {
    #[test]
    fn preserves_source_coordinates(line in 1usize..=usize::MAX, name in "[a-z]{1,8}") {
        let path = Path::new(&name);
        let diagnostic = literal_diagnostic(path, RULE, line, KIND);
        assert_eq!(diagnostic.path, path);
        assert_eq!(diagnostic.line, line);
        assert_eq!(diagnostic.rule, RULE);
    }
}
