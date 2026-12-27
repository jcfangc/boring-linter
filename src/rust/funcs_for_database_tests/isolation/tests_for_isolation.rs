//! Syntax errors matter only for a file in a database test suite.
use super::DatabaseTestReview;
use std::path::Path;
const SUITE: &str = "tests/migrations.rs";
const OTHER: &str = "tests/ordinary.rs";
const INVALID: &str = "fn (";
#[test]
fn errors_are_scoped_to_database_sources() {
    assert!(DatabaseTestReview::isolation(Path::new(SUITE), INVALID).is_err());
    assert!(
        DatabaseTestReview::isolation(Path::new(OTHER), INVALID)
            .unwrap()
            .is_empty()
    );
}
proptest::proptest! {
    #[test]
    fn reason_applies_to_just_one_declaration(padding in 0..8usize,reason in proptest::bool::ANY) {
        let note=if reason {"// boring:reason[96] Exercises a pure parser with no database.\n"} else {""};
        let source=format!("{}{note}#[test] fn first() {{}}\n#[test] fn next() {{}}","\n".repeat(padding));
        let findings=DatabaseTestReview::isolation(Path::new(SUITE),&source).unwrap();
        assert_eq!(findings.len(),2-usize::from(reason));
        assert!(findings.iter().any(|d|d.line==padding+2+usize::from(reason)));
    }
}
