use super::test_support_for_read_scope::verify;
const SQL: &str = "WITH RECURSIVE seq AS (SELECT 1 AS n UNION ALL SELECT n+1 FROM seq WHERE n<4) SELECT * FROM seq";
#[test]
fn recursive_alias_visible_inside_own_body() {
    verify(SQL, &[]);
}
proptest::proptest! {
    #[test]
    fn nonrecursive_self_name_is_physical(name in "rel_[a-z]{1,10}") {
        let sql = format!("WITH {name} AS (SELECT * FROM {name}) SELECT * FROM {name}");
        verify( &sql, &[name.as_str()]);
    }
}
