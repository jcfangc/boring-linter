//! Inspect the actual visitor report, including multiplicity, without executing the snippets.
use crate::consts::Risk;
use std::path::Path;
const FILE: &str = "case.rs";
pub(super) fn verify(source: &str, risk: &Risk, lines: &[usize]) {
    let reports = super::scan(Path::new(FILE), source).unwrap();
    let actual = reports
        .iter()
        .filter(|item| item.rule == risk.code)
        .map(|item| item.line);
    assert!(actual.eq(lines.iter().copied()), "{source:?}");
}
