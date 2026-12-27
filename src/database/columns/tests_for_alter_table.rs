use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 54;
const SQL: &str = "ALTER TABLE t DROP COLUMN obsolete,\n ADD a int,\n ADD COLUMN b text NOT NULL;";
const EXPECTED: &[usize] = &[2, 3];

#[test]
fn non_addition_does_not_hide_later_columns() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn only_additions_require_expansion_review(name in "item_[a-z]{1,10}") {
        let sql = format!("ALTER TABLE t ADD COLUMN {name} text NOT NULL;");
        verify(FILE, &sql, RULE_NUMBER, &[1]);
    }
}
