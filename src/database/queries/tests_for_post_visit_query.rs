use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "SELECT 1 UNION ALL TABLE sample_item;\nDELETE FROM sample_item";
const EXPECTED: &[usize] = &[2];
#[test]
fn set_command() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_shadow_ends(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM (WITH {name} AS (SELECT 1) SELECT * FROM {name}) a, {name};\nDELETE FROM {name}");
        verify(FILE, &sql, RULE, &[2]);
    }
}
