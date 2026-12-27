#[test]
fn find_binds_the_id() {
    assert!(orchard::FIND.contains("WHERE id = $1"));
}
