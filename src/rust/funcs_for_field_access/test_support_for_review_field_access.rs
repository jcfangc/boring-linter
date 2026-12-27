use std::path::Path;
const FILE: &str = "case.rs";
const CODE: &str = "RUST_NESTED_FIELD_ACCESS";
pub(super) fn verify(source: &str, expected: &[usize]) {
    let reports = super::review_field_access(Path::new(FILE), source).unwrap();
    assert!(reports.iter().all(|report| report.rule == CODE));
    assert!(
        reports
            .iter()
            .map(|report| report.line)
            .eq(expected.iter().copied()),
        "{source:?}"
    );
}
