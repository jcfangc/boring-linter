use super::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "\u{feff}BEGIN";
const EXPECTED: &[usize] = &[1];

#[test]
fn bom_precedes_transaction() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn quoted_comment_cannot_authorize(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT '-- boring:reason[58] {name}';\nBEGIN");
        verify(FILE, &sql, RULE, &[2]);
    }
}
