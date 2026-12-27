use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "(SELECT * FROM a,b WHERE a.id=b.id FOR UPDATE) FOR SHARE OF b";
const EXPECTED: &[usize] = &[1];
#[test]
fn inner_unqualified_lock() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn both_levels_qualified(name in "rel_[a-z]{1,9}") {
        let sql = format!("(SELECT * FROM {name},b WHERE {name}.id=b.id FOR UPDATE OF {name}) FOR SHARE OF b");
        verify(FILE, &sql, RULE, &[]);
    }
}
