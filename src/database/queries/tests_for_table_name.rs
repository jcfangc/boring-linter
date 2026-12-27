use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "SELECT * FROM s.sample_item;\nDELETE FROM s.sample_item";
const EXPECTED: &[usize] = &[2];
#[test]
fn qualified_delete() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn distinct_schema(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM s.{name};\nDELETE FROM x.{name}");
        verify(FILE, &sql, RULE, &[]);
    }
}
