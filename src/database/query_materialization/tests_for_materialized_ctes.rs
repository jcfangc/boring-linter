use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 86;
const SQL: &str = "WITH c AS NOT MATERIALIZED (SELECT 1) SELECT * FROM c";
const EXPECTED: &[usize] = &[];
#[test]
fn negative_hint() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn anchor_on_alias(name in "rel_[a-z]{1,9}") {
        let sql = format!("WITH\n{name} AS MATERIALIZED (SELECT 1) SELECT * FROM {name}");
        verify(FILE, &sql, RULE, &[2]);
    }
}
