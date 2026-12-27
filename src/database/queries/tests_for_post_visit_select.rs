use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "WITH a AS (SELECT 1), b AS (DELETE FROM sample_item RETURNING *) SELECT * FROM a; DELETE FROM sample_item";
const EXPECTED: &[usize] = &[];
#[test]
fn cte_sibling_write() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn resume_outer_inputs(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM (SELECT 1) s JOIN {name} ON TRUE;\nDELETE FROM {name}");
        verify(FILE, &sql, RULE, &[2]);
    }
}
