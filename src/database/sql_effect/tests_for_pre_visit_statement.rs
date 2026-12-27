use super::{test_support_for_effect::parse, *};
#[test]
fn cte_write_survives_a_read_root() {
    assert!(matches!(
        effect(&parse(
            "WITH gone AS (DELETE FROM apples RETURNING *) SELECT * FROM gone"
        )),
        Effect::Write("DELETE")
    ));
}
proptest::proptest! {
    #[test]
    fn read_siblings_cannot_hide_an_update(alias in "cte_[a-z]{1,8}") {
        let sql = format!("WITH a AS (SELECT 1), {alias} AS (UPDATE t SET i=2 RETURNING i) SELECT * FROM {alias}");
        assert!(matches!(effect(&parse(&sql)), Effect::Write("UPDATE")));
    }
}
