#[test]
fn reads_total() {
    assert_eq!(orchard::totals::total(), 6);
}
