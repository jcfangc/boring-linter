use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "WITH apples AS (SELECT 1) SELECT * FROM public.apples";
const EXPECTED: &[&str] = &["public.apples"];
#[test]
fn qualified_name_bypasses_alias() {
    verify(OperationKind::Query, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn unqualified_alias_is_hidden(name in "rel_[a-z]{1,10}") {
        let sql = format!("WITH {name} AS (SELECT * FROM seed) SELECT * FROM {name}");
        verify(OperationKind::Query, &sql, &["seed"]);
    }
}
