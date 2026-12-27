#[test]
fn restock_returns_the_new_quantity() {
    assert!(orchard::RESTOCK.contains("RETURNING stock"));
}
