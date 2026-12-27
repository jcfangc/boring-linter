use super::test_support_for_shared_writes::verify;
const FIRST: &str = "UPDATE other SET balance=1 FROM t";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[];
const RIGHT: &[usize] = &[];
#[test]
fn distinct_target() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn alias_keeps_relation(name in "col_[a-z]{1,9}") {
        let first = format!("UPDATE t AS renamed SET {name}=2");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[1], &[1]);
    }
}
