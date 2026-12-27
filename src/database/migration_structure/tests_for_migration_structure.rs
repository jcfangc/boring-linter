use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 77;
const SQL: &str = "-- boring:reason[77] Per-session scratch storage.\nCREATE TEMP TABLE a(id int);\nCREATE TABLE b(id int);";
const EXPECTED: &[usize] = &[3];

#[test]
fn local_reason_does_not_cover_next_action() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn report_each_object_change(name in "item_[a-z]{1,10}") {
        let sql = format!("CREATE TABLE {name}(id int);\nALTER TABLE {name} ADD amount int;\nDROP TABLE {name};");
        verify(FILE, &sql, RULE_NUMBER, &[1, 2, 3]);
    }
}
