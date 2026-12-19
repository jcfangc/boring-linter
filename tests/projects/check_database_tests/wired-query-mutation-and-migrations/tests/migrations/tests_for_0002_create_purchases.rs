#[test]
fn purchases_require_a_price() {
    let sql = include_str!("../../migrations/0002_create_purchases.sql");
    assert!(sql.contains("price integer NOT NULL"));
}
