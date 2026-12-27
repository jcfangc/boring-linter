//! Compare complete, ordered Python source locations, including repeated hits on a line.
use super::{Path, review_literals};
const FILE: &str = "case.py";

pub(super) fn check(source: &str, expected: &[usize]) {
    let rows = review_literals(Path::new(FILE), source).unwrap();
    assert_eq!(
        rows.iter().map(|row| row.line).collect::<Vec<_>>(),
        expected,
        "{source}"
    );
}
