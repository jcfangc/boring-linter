use super::test_support_for_read_scope::verify;
const SQL: &str = "WITH a AS (SELECT * FROM seed), b AS (SELECT * FROM a) SELECT * FROM b";
const EXPECTED: &[&str] = &["seed"];
#[test]
fn next_sibling_sees_finished_alias() {
    verify(SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn future_alias_is_still_physical(name in "rel_[a-z]{1,10}") {
        let sql = format!("WITH a AS (SELECT * FROM {name}), {name} AS (SELECT 1) SELECT * FROM a");
        verify( &sql, &[name.as_str()]);
    }
}
