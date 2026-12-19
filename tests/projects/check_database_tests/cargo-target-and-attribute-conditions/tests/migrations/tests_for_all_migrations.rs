#[test]
fn schema_includes_prices() {
    let sql = include_str!("../../migrations/0001_init.sql");
    assert!(sql.contains("price integer NOT NULL"));
}
