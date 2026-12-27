use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "SELECT * FROM sample_item(1); DELETE FROM sample_item";
const EXPECTED: &[usize] = &[];
#[test]
fn skip_table_function() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn inline_view_source(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM (SELECT * FROM {name}) a;\nDELETE FROM {name}");
        verify(FILE, &sql, RULE, &[2]);
    }
}
