use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 57;
const SQL: &str =
    "SELECT * FROM c, a JOIN b ON sample_item;\nSELECT * FROM a JOIN b ON sample_item";
const EXPECTED: &[usize] = &[2];
#[test]
fn second_comma_source() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_join_once(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM (a JOIN b ON {name}) s;\nSELECT * FROM a JOIN b ON {name}");
        verify(FILE, &sql, RULE, &[2]);
    }
}
