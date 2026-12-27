use super::test_support_for_shared_writes::verify;
const FIRST: &str = "INSERT INTO t (id) VALUES (1) ON CONFLICT (id) DO NOTHING";
const SECOND: &str = "UPDATE t SET balance=1";
const LEFT: &[usize] = &[];
const RIGHT: &[usize] = &[];
#[test]
fn ignore_conflict() {
    verify(FIRST, SECOND, LEFT, RIGHT);
}
proptest::proptest! {
    #[test]
    fn conflict_update(name in "col_[a-z]{1,9}") {
        let first = format!("INSERT INTO t (id) VALUES (1) ON CONFLICT (id) DO \nUPDATE SET {name}=2");
        let second = format!("UPDATE t SET {name}=1");
        verify(&first, &second, &[1], &[1]);
    }
}
