//! Check one rule against an in-memory SQL file, always rejecting parse gaps.
use std::path::Path;
const PARSE: u16 = 60;
pub(super) fn verify(path: &str, sql: &str, rule: u16, expected: &[usize]) {
    let input = Path::new(path);
    let mut result = super::scan(&[input], &[rule, PARSE], None, |_| {
        // Give the scanner exactly the supplied file contents.
        Ok(sql.to_owned())
    })
    .unwrap();
    // Stale headers are detected after statements. Compare in the CLI’s source order.
    result.diagnostics.sort_unstable_by_key(|row| row.line);
    let selected = crate::rules::by_number(rule).unwrap();
    assert!(
        result
            .diagnostics
            .iter()
            .all(|row| row.rule == selected.code && row.path == input),
        "unexpected SQL diagnostic for {sql}"
    );
    assert!(
        result
            .diagnostics
            .iter()
            .map(|row| row.line)
            .eq(expected.iter().copied()),
        "expected lines {expected:?} for {sql}"
    );
    // boring:reason[51] Keep the same sorted report for path, rule and line checks.
}
