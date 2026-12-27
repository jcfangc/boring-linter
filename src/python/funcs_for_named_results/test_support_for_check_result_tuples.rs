//! Verify API ownership, annotation line and the exact number of return positions.
use super::check_result_tuples;
use std::path::Path;
const PATH: &str = "api.py";
pub(super) fn verify(source: &str, name: &str, line: usize, arity: usize) {
    let rows = check_result_tuples(Path::new(PATH), source).unwrap();
    assert_eq!(rows.len(), 1, "{source}");
    let row = rows.first().unwrap();
    assert_eq!(row.line, line);
    assert_eq!(row.rule, "PYTHON_RESULT_TUPLE");
    assert_eq!(
        row.cause,
        format!("Function {name} declares a return tuple with {arity} positional items.")
    );
}
pub(super) fn clean(source: &str) {
    assert!(
        check_result_tuples(Path::new(PATH), source)
            .unwrap()
            .is_empty(),
        "{source}"
    );
}
