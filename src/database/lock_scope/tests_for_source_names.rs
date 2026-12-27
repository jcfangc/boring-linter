use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM (SELECT * FROM t) d WHERE t.id=$1 FOR UPDATE";
const EXPECTED: &[usize] = &[1];
#[test]
fn derived_body_is_private() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn second_source_visible(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM a,{name} WHERE {name}.id=$1 FOR SHARE OF a");
        verify(FILE, &sql, RULE, &[]);
    }
}
