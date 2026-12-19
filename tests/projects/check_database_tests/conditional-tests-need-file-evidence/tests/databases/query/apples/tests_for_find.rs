#[test]
fn lookup_takes_an_id() {
    assert!(orchard::databases::query::apples::find::query().contains("id = $1"));
}
