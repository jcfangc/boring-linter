use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 93;
const SQL: &str = "INSERT INTO jobs VALUES (1) ON CONFLICT (id) DO NOTHING";
const EXPECTED: &[usize] = &[];
#[test]
fn column_scope_is_explicit() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn unqualified_ignore(name in "rel_[a-z]{1,9}") {
        let sql = format!("INSERT INTO {name} VALUES (1) ON CONFLICT DO NOTHING");
        verify(FILE, &sql, RULE, &[1]);
    }
}
