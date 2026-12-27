#[test]
fn preserves_small_amounts() {
    assert_eq!(super::capped(10), 10);
}
