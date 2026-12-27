//! Verify the exact read signature as well as each adjacent-write match.
const FILE: &str = "run.sql";
const WRITE: &[usize] = &[2];
const RULE: u16 = 58;
pub(super) fn verify(sql: &str, expected: &[&str]) {
    crate::database::relation_signature::verify_read_signature(sql, expected);
    // Probe each expected relation with an independent following write.
    for name in expected {
        // Every write must have a preceding physical source.
        let source = format!("{sql};\nDELETE FROM {name}");
        crate::database::test_support_for_scan::verify(FILE, &source, RULE, WRITE);
    }
}
