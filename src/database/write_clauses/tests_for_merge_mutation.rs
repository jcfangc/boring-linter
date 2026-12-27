use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 85;
const SQL: &str = "MERGE INTO t USING s ON t.id=s.id WHEN MATCHED AND s.flag THEN\nDELETE WHEN MATCHED THEN\nUPDATE SET v=s.v";
const EXPECTED: &[usize] = &[2, 3];
#[test]
fn distinct_merge_actions() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn append_is_not_mutation(name in "rel_[a-z]{1,9}") {
        let sql = format!("MERGE INTO {name} USING s ON {name}.id=s.id WHEN NOT MATCHED THEN INSERT(id) VALUES(s.id)");
        verify(FILE, &sql, RULE, &[]);
    }
}
