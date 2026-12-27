use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "SELECT * FROM sample_item;\nWITH a AS (SELECT 1) UPDATE sample_item SET x=1";
const EXPECTED: &[usize] = &[2];
#[test]
fn wrapped_update() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn wrapped_write_breaks_chain(name in "rel_[a-z]{1,9}") {
        let sql = format!("WITH a AS (SELECT * FROM {name}) DELETE FROM b;\nDELETE FROM {name}");
        verify(FILE, &sql, RULE, &[]);
    }
}
