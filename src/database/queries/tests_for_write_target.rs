use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "TABLE sample_item;\nUPDATE b SET x=1 FROM sample_item";
const EXPECTED: &[usize] = &[];
#[test]
fn ignore_update_source() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn delete_using_is_not_target(name in "rel_[a-z]{1,9}") {
        let sql = format!("TABLE {name};\nDELETE FROM b USING {name}");
        verify(FILE, &sql, RULE, &[]);
    }
}
