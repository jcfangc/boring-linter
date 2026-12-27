use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM a JOIN b ON a.id=b.id WHERE b.active FOR UPDATE OF a";
const EXPECTED: &[usize] = &[];
#[test]
fn joined_alias_visible() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn join_alias_hides_members(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM (a JOIN b ON a.id=b.id) {name} WHERE a.id=$1 FOR UPDATE OF {name}");
        verify(FILE, &sql, RULE, &[1]);
    }
}
