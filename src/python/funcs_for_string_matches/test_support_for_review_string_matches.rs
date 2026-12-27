//! Compare parser locations and rule identity against independently supplied expectations.
use super::review_string_matches;
use std::path::Path;
const FILE: &str = "states.py";
const CODE: &str = "PYTHON_STRING_MATCH";

pub(super) fn verify(source: &str, threshold: usize, expected: &[usize]) {
    let path = Path::new(FILE);
    let rows = review_string_matches(path, source, threshold).unwrap();
    assert!(rows.iter().all(|row| row.rule == CODE && row.path == path));
    assert!(
        rows.iter().map(|row| row.line).eq(expected.iter().copied()),
        "{source}: expected {expected:?}"
    );
}
