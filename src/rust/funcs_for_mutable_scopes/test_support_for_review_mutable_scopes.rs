use std::path::Path;
const FILE: &str = "scope.rs";
const RULE: &str = "RUST_MUTABLE_SCOPE";
pub(super) fn verify(source: &str, expected: &[usize]) {
    let reports = super::review_mutable_scopes(Path::new(FILE), source).unwrap();
    assert!(reports.iter().all(|item| item.rule == RULE));
    assert!(
        reports
            .iter()
            .map(|item| item.line)
            .eq(expected.iter().copied()),
        "{source:?}"
    );
}
