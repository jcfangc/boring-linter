#[cfg(feature = "upgrades")]
#[test]
fn upgrade_extends_the_original_table() {
    assert!(include_str!("../../migrations/0001_init.sql").contains("CREATE TABLE apples"));
    assert!(include_str!("../../migrations/0002_weight.sql").contains("ALTER TABLE apples"));
}
