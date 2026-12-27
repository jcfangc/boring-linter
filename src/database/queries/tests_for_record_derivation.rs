use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 57;
const SQL: &str = "SELECT CASE WHEN sample_item THEN 1 END;\nSELECT CASE WHEN sample_item THEN 1 END;\nSELECT CASE WHEN sample_item THEN 1 END";
const EXPECTED: &[usize] = &[2, 3];
#[test]
fn all_repeats() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn different_predicate(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT CASE WHEN {name} THEN 1 END; SELECT CASE WHEN NOT {name} THEN 1 END");
        verify(FILE, &sql, RULE, &[]);
    }
}
