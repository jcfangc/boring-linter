use super::test_support_for_shared_writes::verify;
const FIRST: &str = "DELETE FROM t";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[];
const RIGHT: &[usize] = &[];
#[test]
fn skip_delete() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn nested_cte(name in "col_[a-z]{1,9}") {
        let first = format!("WITH a AS (UPDATE t SET {name}=3 RETURNING *) SELECT * FROM a");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[1], &[1]);
    }
}
