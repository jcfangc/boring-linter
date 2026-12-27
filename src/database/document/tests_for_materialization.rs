use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 59;
const SQL: &str = "-- boring:materialization {\"name\":\"saved\",\"final\":\"TODO\"}\nCREATE MATERIALIZED VIEW saved AS SELECT 1;";
const EXPECTED: &[usize] = &[1, 2];

#[test]
fn final_condition_must_be_meaningful() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn exact_matching_view_consumes_declaration(name in "item_[a-z]{1,10}") {
        let sql = format!("-- boring:materialization {{\"name\":\"{name}\",\"final\":\"Closed period\"}}\nCREATE MATERIALIZED VIEW {name} AS SELECT 1;");
        verify(FILE, &sql, RULE_NUMBER, &[]);
    }
}
