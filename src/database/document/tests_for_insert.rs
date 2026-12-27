use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 59;
const SQL: &str = "-- boring:materialization {\"name\":\"saved\",\"final\":\"Closed period\"}\n-- boring:materialization {\"name\":\"saved\",\"final\":\"Archived result\"}\nSELECT 1;";
const EXPECTED: &[usize] = &[1, 2];

#[test]
fn duplicate_does_not_move_original_stale_location() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn duplicate_table_rejected_at_second_header(name in "item_[a-z]{1,10}") {
        let sql = format!("-- boring:table {{\"name\":\"{name}\",\"purpose\":\"Keep receipts\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}}\n-- boring:table {{\"name\":\"{name}\",\"purpose\":\"Keep receipts\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}}\nCREATE TABLE {name}(id int);");
        verify(FILE, &sql, 53, &[2]);
    }
}
