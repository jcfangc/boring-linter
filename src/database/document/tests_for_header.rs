use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 53;
const SQL: &str = "/* -- boring:table {\"name\":\"t\",\"purpose\":\"Store receipts\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]} */\nCREATE TABLE t(id int);";
const EXPECTED: &[usize] = &[2];

#[test]
fn block_comments_cannot_authorize_a_table() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn late_header_is_never_consumed(name in "item_[a-z]{1,10}") {
        let sql = format!("SELECT 1;\n-- boring:table {{\"name\":\"{name}\",\"purpose\":\"Store receipts\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}}\nCREATE TABLE {name}(id int);");
        verify(FILE, &sql, RULE_NUMBER, &[2, 3]);
    }
}
