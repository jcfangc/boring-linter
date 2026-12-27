use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str =
    "SELECT * FROM jobs j WHERE EXISTS (SELECT 1 FROM other j WHERE j.active) FOR UPDATE";
const EXPECTED: &[usize] = &[1];
#[test]
fn inner_alias_shadows_outer() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn real_correlation(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM {name} WHERE EXISTS (SELECT 1 FROM x WHERE x.id={name}.id) FOR UPDATE");
        verify(FILE, &sql, RULE, &[]);
    }
}
