#[test]
fn apples_have_a_key() {
    let sql = include_str!("../../migrations/0001_create_apples.sql");
    assert!(sql.contains("id bigint PRIMARY KEY"));
}
