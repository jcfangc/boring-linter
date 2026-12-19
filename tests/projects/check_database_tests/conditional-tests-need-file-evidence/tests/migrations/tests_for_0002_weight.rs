#[test]
fn weight_is_nullable() {
    let migration = include_str!("../../migrations/0002_weight.sql");
    assert!(migration.contains("weight integer;"));
}
