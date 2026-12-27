use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM jobs j WHERE jobs.id=$1 FOR UPDATE";
const EXPECTED: &[usize] = &[1];
#[test]
fn alias_hides_physical_name() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn schema_is_not_qualifier(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM shop.{name} WHERE {name}.id=$1 FOR UPDATE");
        verify(FILE, &sql, RULE, &[]);
    }
}
