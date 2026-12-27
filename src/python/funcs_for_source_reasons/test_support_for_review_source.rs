//! Exercise Python visitors through the same parser and reason pass used by check.
use super::*;
const FILE: &str = "sample.py";
pub(super) fn count(source: &str, rule: &str) -> usize {
    // Tuple checks use their own traversal, while materialization and branch checks run together.
    let mode = if rule == TUPLE {
        // Select only anonymous tuple evidence.
        SourceReview::Tuples
    } else {
        // Count only the requested subset of loop visitor results.
        SourceReview::Loops
    };
    review_source(Path::new(FILE), source, mode)
        .unwrap()
        .iter()
        .filter(|row| row.rule == rule)
        .count()
}
