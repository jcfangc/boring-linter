#[test]
fn apples_have_a_primary_key() {
    assert!(include_str!("../../migrations/0001_init.sql").contains("id bigint PRIMARY KEY"));
}
