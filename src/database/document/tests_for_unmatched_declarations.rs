use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 53;
const SQL: &str = "-- boring:table {\"name\":\"t\",\"purpose\":\"Store receipts\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}\nSELECT 'CREATE TABLE t(id int)';";
const EXPECTED: &[usize] = &[1];

#[test]
fn string_content_is_not_a_table_definition() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn stale_and_missing_names_are_both_visible(name in "item_[a-z]{1,10}") {
        let sql = format!("-- boring:table {{\"name\":\"old\",\"purpose\":\"Store receipts\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}}\nCREATE TABLE {name}(id int);");
        verify(FILE, &sql, RULE_NUMBER, &[1, 2]);
    }
}
