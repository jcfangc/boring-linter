use orchard::databases::query::apples::find_by_id::FIND;

#[test]
fn lookup_binds_the_id() {
    assert!(FIND.contains("WHERE id = $1"));
}
