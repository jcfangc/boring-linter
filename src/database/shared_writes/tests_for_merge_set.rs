use super::test_support_for_shared_writes::verify;
const FIRST: &str = "MERGE INTO t USING s ON t.id=s.id WHEN MATCHED THEN DELETE";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[];
const RIGHT: &[usize] = &[];
#[test]
fn delete_has_no_columns() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn explicit_arm(name in "col_[a-z]{1,9}") {
        let first = format!("MERGE INTO t USING s ON t.id=s.id WHEN MATCHED THEN \nUPDATE SET {name}=2");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[2], &[1]);
    }
}
