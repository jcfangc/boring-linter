use std::path::Path;
const FILE: &str = "case.py";
const CODE: &str = "PYTHON_SCRIPT_VARIABLE_ANNOTATION";
pub(super) fn verify(source: &str, expected: &[usize]) {
    let reports = super::review_variable_annotations(Path::new(FILE), source).unwrap();
    assert!(reports.iter().all(|report| report.rule == CODE));
    assert!(
        reports
            .iter()
            .map(|report| report.line)
            .eq(expected.iter().copied()),
        "{source:?}"
    );
}
