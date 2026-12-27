use std::path::Path;
const FILE: &str = "case.rs";
const CODE: &str = "RUST_MAGIC_LITERAL";
pub(super) fn verify(source: &str, expected: &[usize]) {
    let reports = super::review_literals(Path::new(FILE), source).unwrap();
    assert!(reports.iter().all(|report| report.rule == CODE));
    assert!(
        reports
            .iter()
            .map(|report| report.line)
            .eq(expected.iter().copied()),
        "{source:?}"
    );
}
