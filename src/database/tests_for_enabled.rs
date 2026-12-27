use super::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "BEGIN; DELETE FROM t";
const EXPECTED: &[usize] = &[1];

#[test]
fn only_selected_finding() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn unselected_unbounded_delete_remains_silent(name in "rel_[a-z]{1,9}") {
        let sql = format!("DELETE FROM {name}");
        verify(FILE, &sql, RULE, &[]);
    }
}
