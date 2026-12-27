use super::test_support_for_shared_writes::verify;
const FIRST: &str = "MERGE INTO t USING s ON t.id=s.id WHEN MATCHED AND s.x THEN DELETE\nWHEN MATCHED THEN UPDATE SET balance=3";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[2];
const RIGHT: &[usize] = &[1];
#[test]
fn locate_second_arm() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn disjoint_arm(name in "col_[a-z]{1,9}") {
        let first = format!("MERGE INTO t USING s ON t.id=s.id WHEN MATCHED THEN UPDATE SET other_{name}=1");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[], &[]);
    }
}
