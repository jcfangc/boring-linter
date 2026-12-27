#[test]
fn ordinary() {
    assert_eq!(std::env::var("DATABASE_URL").unwrap(), "unchanged");
}
