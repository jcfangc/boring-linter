use crate::database::test_support_for_scan::verify;
const FILE: &str = "src/databases/mutation/orders/submit.sql";
const RULE: u16 = 84;
const SQL: &str = "WITH a AS (DELETE FROM t) UPDATE b SET x=1 RETURNING *";
const EXPECTED: &[usize] = &[1];
#[test]
fn outer_return_does_not_cover_cte() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn explicit_rows(name in "rel_[a-z]{1,9}") {
        let sql = format!("DELETE FROM {name} WHERE id=$1 RETURNING id");
        verify(FILE, &sql, RULE, &[]);
    }
}
