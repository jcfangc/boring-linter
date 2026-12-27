use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 85;
const SQL: &str = "DELETE\nFROM jobs WHERE id=$1";
const EXPECTED: &[usize] = &[1];
#[test]
fn use_keyword_not_target() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn cte_keyword_position(name in "rel_[a-z]{1,9}") {
        let sql = format!("WITH changed AS (\n UPDATE {name} SET x=1 RETURNING *) SELECT * FROM changed");
        verify(FILE, &sql, RULE, &[2]);
    }
}
