//! Parse errors identify the exact source in a multi-file traversal.
use super::parse;
use std::path::Path;
const FILE: &str = "src/bad.rs";
const INVALID: &str = "fn (";
#[test]
fn malformed_source_preserves_the_path() {
    assert!(
        parse(Path::new(FILE), INVALID)
            .err()
            .unwrap()
            .to_string()
            .contains(FILE)
    );
}
proptest::proptest! {
    #[test]
    fn keeps_each_declaration(n in 0..9usize) {
        let text=(0..n).map(|i|format!("fn f{i}() {{}}")).collect::<String>();
        assert_eq!(parse(Path::new(FILE),&text).unwrap().items.len(),n);
    }
}
