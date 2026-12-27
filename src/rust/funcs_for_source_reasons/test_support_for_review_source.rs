//! Parse complete Rust snippets and count only the requested diagnostic.
use super::*;
const FILE: &str = "input.rs";

pub(super) fn count(source: &str, rule: &str) -> usize {
    // Branch and materialization diagnostics share one visitor but remain distinct.
    let mode = match rule {
        // Tuple syntax is independent of ownership.
        TUPLE => SourceReview::Tuples,
        // Parameter checks operate on signatures.
        BORROW_PARAMETER => SourceReview::BorrowParameters,
        // All remaining callers exercise loop or allocation evidence.
        _ => SourceReview::Loops,
    };
    review_source(Path::new(FILE), source, mode)
        .unwrap()
        .into_iter()
        .filter(|row| row.rule == rule)
        .count()
}
