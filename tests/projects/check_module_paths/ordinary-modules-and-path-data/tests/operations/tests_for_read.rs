#[test]
fn reads_path() {
    assert_eq!(orchard::query::apples::path(), "apples");
}
