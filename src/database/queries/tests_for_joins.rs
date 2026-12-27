use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 57;
const SQL: &str = "SELECT * FROM a JOIN b ON a.sample_item=b.x;\nSELECT * FROM a LEFT JOIN b ON a.sample_item = b.x";
const EXPECTED: &[usize] = &[2];
#[test]
fn cross_join_kinds() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn using_has_no_predicate(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM a JOIN b USING ({name}); SELECT * FROM a JOIN b USING ({name})");
        verify(FILE, &sql, RULE, &[]);
    }
}
