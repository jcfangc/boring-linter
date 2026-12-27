use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 85;
const SQL: &str = "WITH a AS (UPDATE jobs SET x=1 RETURNING *) SELECT x FROM a";
const EXPECTED: &[usize] = &[1];
#[test]
fn nested_update_is_visible() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_write_behind_plan_only(name in "rel_[a-z]{1,9}") {
        let sql = format!("EXPLAIN WITH a AS (DELETE FROM {name} RETURNING *) SELECT * FROM a");
        verify(FILE, &sql, RULE, &[]);
    }
}
