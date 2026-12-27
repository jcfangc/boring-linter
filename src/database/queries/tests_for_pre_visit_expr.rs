use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 57;
const SQL: &str =
    "SELECT EXISTS (SELECT 1 FROM sample_item);\nSELECT EXISTS (SELECT 1 FROM sample_item)";
const EXPECTED: &[usize] = &[2];
#[test]
fn repeated_exists() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn simple_projection(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT {name}; SELECT {name}");
        verify(FILE, &sql, RULE, &[]);
    }
}
