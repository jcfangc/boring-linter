//! Isolate one Rust layout signal per scenario and verify all reported lines in order.
use super::{IntentBoundaries, Path, check_intent_comments};

const FILE: &str = "input.rs";
const WIDTH: usize = 4;
const DEPTH: usize = 2;

pub(super) fn boundaries(keywords: &[&str]) -> IntentBoundaries {
    IntentBoundaries {
        blank_line: false,
        brace: false,
        indentation: false,
        // boring:reason[24] The public boundary configuration owns the short keyword list supplied by each test.
        keywords: keywords.iter().map(|word| (*word).into()).collect(),
        brace_depth: DEPTH.try_into().unwrap(),
        indent_depth: DEPTH.try_into().unwrap(),
        indent_width: WIDTH.try_into().unwrap(),
    }
}

pub(super) fn check(source: &str, options: &IntentBoundaries, expected: &[usize]) {
    let rows = check_intent_comments(Path::new(FILE), source, options).unwrap();
    assert_eq!(
        rows.iter().map(|row| row.line).collect::<Vec<_>>(),
        expected,
        "{source}"
    );
}

pub(super) fn braces(depth: usize) -> IntentBoundaries {
    IntentBoundaries {
        brace: true,
        brace_depth: depth.try_into().unwrap(),
        ..boundaries(&[])
    }
}
