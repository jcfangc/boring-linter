use super::test_support_for_shared_writes::verify;
const FIRST: &str = "UPDATE t SET a=2,balance=3";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[1];
const RIGHT: &[usize] = &[1];
#[test]
fn column_overlap() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn distinct_case(name in "col_[a-z]{1,9}") {
        let first = format!("UPDATE t SET \"Z{name}\"=2");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[], &[]);
    }
}
