use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 83;
const SQL: &str = "DELETE FROM jobs WHERE (((TRUE)))";
const EXPECTED: &[usize] = &[1];
#[test]
fn parenthesized_true() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nonliteral_is_not_a_literal(name in "rel_[a-z]{1,9}") {
        let sql = format!("UPDATE {name} SET x=1 WHERE TRUE AND flag");
        verify(FILE, &sql, RULE, &[]);
    }
}
