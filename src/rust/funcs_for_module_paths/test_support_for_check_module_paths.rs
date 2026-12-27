use std::path::Path;
const FILE: &str = "case.rs";
const CODE: &str = "RUST_MODULE_PATH";
pub(super) fn verify(source: &str, expected: &[usize]) {
    let reports = super::check_module_paths(Path::new(FILE), source).unwrap();
    assert!(reports.iter().all(|report| report.rule == CODE));
    assert!(
        reports
            .iter()
            .map(|report| report.line)
            .eq(expected.iter().copied()),
        "{source:?}"
    );
}
