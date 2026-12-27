use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 87;
const SQL: &str = "CREATE TRIGGER audit AFTER INSERT ON t EXECUTE FUNCTION record();";
const EXPECTED: &[usize] = &[1];
#[test]
fn trigger_function() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn rule_instead_nothing(name in "rel_[a-z]{1,9}") {
        let sql = format!("CREATE RULE keep AS ON DELETE TO {name} DO INSTEAD NOTHING");
        verify(FILE, &sql, RULE, &[1]);
    }
}
