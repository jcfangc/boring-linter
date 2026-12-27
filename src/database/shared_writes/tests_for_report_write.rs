use super::test_support_for_shared_writes::verify;
const FIRST: &str = "SELECT 1;\n\nUPDATE t SET balance=1";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[3];
const RIGHT: &[usize] = &[1];
#[test]
fn statement_position() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn sql_comment(name in "col_[a-z]{1,9}") {
        let first = format!("-- {name}\nUPDATE t SET {name}=1");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[2], &[1]);
    }
}
