use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM t) AND t.id=$1 FOR SHARE";
const EXPECTED: &[usize] = &[];
#[test]
fn restore_visibility_after_nested_query() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn sibling_sees_outer_alias(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM {name} WHERE EXISTS (SELECT 1 FROM {name}) AND EXISTS (SELECT 1 FROM b WHERE b.id={name}.id) FOR UPDATE");
        verify(FILE, &sql, RULE, &[]);
    }
}
