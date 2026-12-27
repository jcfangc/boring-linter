use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "TABLE sample_item; SELECT 1; DELETE FROM sample_item";
const EXPECTED: &[usize] = &[];
#[test]
fn intervening_query_resets_reads() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn only_immediate_write(name in "rel_[a-z]{1,9}") {
        let sql = format!("TABLE {name};\nDELETE FROM {name};\nDELETE FROM {name}");
        verify(FILE, &sql, RULE, &[2]);
    }
}
