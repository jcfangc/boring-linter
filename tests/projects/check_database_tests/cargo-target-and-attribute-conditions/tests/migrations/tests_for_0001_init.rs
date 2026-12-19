#[test]
fn apples_have_a_key() {
    let sql = include_str!("../../migrations/0001_init.sql");
    assert!(sql.contains("id bigint PRIMARY KEY"));
}
