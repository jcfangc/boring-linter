use super::test_support_for_shared_writes::verify;
const FIRST: &str =
    "-- boring:reason[91] Revision guard serializes both updates.\nUPDATE t SET balance=1";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[];
const RIGHT: &[usize] = &[1];
#[test]
fn local_reason_keeps_peer() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn independent_site(name in "col_[a-z]{1,9}") {
        let first = format!("-- boring:reason[91] Revision guard serializes the first update.\nUPDATE t SET {name}=1;\nUPDATE t SET {name}=1");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[3], &[1]);
    }
}
