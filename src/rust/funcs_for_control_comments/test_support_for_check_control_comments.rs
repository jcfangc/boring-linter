use std::path::Path;
const FILE: &str = "case.rs";
const CODE: &str = "CONTROL_FLOW_INTENT_COMMENT";
pub(super) fn verify(source: &str, expected: &[usize]) {
    let reports = super::check_control_comments(Path::new(FILE), source).unwrap();
    assert!(reports.iter().all(|report| report.rule == CODE));
    assert!(
        reports
            .iter()
            .map(|report| report.line)
            .eq(expected.iter().copied()),
        "{source:?}"
    );
}
