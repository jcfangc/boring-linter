use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 53;
const SQL: &str = "-- boring:table {\"name\":\"t\",\"purpose\":\"Keep receipts\",\"facts\":[\"id\"],\"derived\":[\"id\"],\"references\":[]}\nCREATE TABLE t(id int);";
const EXPECTED: &[usize] = &[1];

#[test]
fn same_column_cannot_be_fact_and_derived() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn renaming_a_column_invalidates_header(name in "item_[a-z]{1,10}") {
        let sql = format!("-- boring:table {{\"name\":\"t\",\"purpose\":\"Keep receipts\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}}\nCREATE TABLE t({name} int);");
        verify(FILE, &sql, RULE_NUMBER, &[1]);
    }
}
