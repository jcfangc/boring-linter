//! Compare parser locations and rule identity against independently supplied expectations.
use super::check_nesting;
use std::path::Path;
const FILE: &str = "nested.rs";
const CODE: &str = "NESTING_DEPTH";

pub(super) fn verify(source: &str, threshold: usize, expected: &[usize]) {
    let path = Path::new(FILE);
    let rows = check_nesting(path, source, threshold).unwrap();
    assert!(rows.iter().all(|row| row.rule == CODE && row.path == path));
    assert!(
        rows.iter().map(|row| row.line).eq(expected.iter().copied()),
        "{source}: expected {expected:?}"
    );
}
