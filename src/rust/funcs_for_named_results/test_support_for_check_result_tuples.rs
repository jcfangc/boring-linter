//! Check exact tuple sites while preserving the declared owner path.
use super::check_result_tuples;
use std::path::Path;
const FILE: &str = "service.rs";
const CODE: &str = "RUST_RESULT_TUPLE";
pub(super) fn verify(source: &str, expected: &[usize]) {
    let path = Path::new(FILE);
    let rows = check_result_tuples(path, source).unwrap();
    assert!(rows.iter().all(|row| row.rule == CODE && row.path == path));
    assert!(
        rows.iter().map(|row| row.line).eq(expected.iter().copied()),
        "{source}"
    );
}
