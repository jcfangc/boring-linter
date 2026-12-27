use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 82;
const SQL: &str = "INSERT INTO jobs VALUES (1)";
const EXPECTED: &[usize] = &[];
#[test]
fn plain_insert_no_overwrite() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn update_on_conflict(name in "rel_[a-z]{1,9}") {
        let sql = format!("INSERT INTO {name} VALUES (1) ON CONFLICT(id) DO UPDATE SET x=1");
        verify(FILE, &sql, RULE, &[1]);
    }
}
