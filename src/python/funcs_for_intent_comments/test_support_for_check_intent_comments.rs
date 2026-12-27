//! Compare normalized diagnostic locations against independent physical line numbers.
use super::*;
const KEYWORDS: [&str; 3] = ["class", "match", "type"];
const FILE: &str = "example.py";
const WIDTH: usize = 4;
const DEPTH: usize = 2;

pub(super) fn verify(source: &str, expected: &[usize]) {
    let boundaries = IntentBoundaries {
        blank_line: true,
        brace: false,
        indentation: true,
        // boring:reason[24] Keep three keywords to exercise both hard and contextual declaration syntax.
        keywords: KEYWORDS.map(String::from).into(),
        brace_depth: DEPTH.try_into().unwrap(),
        indent_depth: DEPTH.try_into().unwrap(),
        indent_width: WIDTH.try_into().unwrap(),
    };
    let findings = check_intent_comments(Path::new(FILE), source, &boundaries).unwrap();
    assert!(
        findings
            .iter()
            .map(|item| item.line)
            .eq(expected.iter().copied()),
        "{source:?} expected {expected:?}"
    );
}
