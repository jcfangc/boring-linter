use super::test_support_for_shared_writes::verify;
const FIRST: &str = "UPDATE other.t SET balance=2";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[];
const RIGHT: &[usize] = &[];
#[test]
fn different_schema() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn same_quoted_table(name in "col_[a-z]{1,9}") {
        let first = format!("UPDATE \"t\" SET {name}=3");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[1], &[1]);
    }
}
