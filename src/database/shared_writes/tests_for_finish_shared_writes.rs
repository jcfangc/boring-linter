use super::test_support_for_shared_writes::verify;
const FIRST: &str = "UPDATE t SET a=1; UPDATE t SET a=2";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[];
const RIGHT: &[usize] = &[];
#[test]
fn repeated_in_one_operation() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn two_sites_one_peer(name in "col_[a-z]{1,9}") {
        let first = format!("UPDATE t SET {name}=1;\nUPDATE t SET {name}=1");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[1, 2], &[1]);
    }
}
