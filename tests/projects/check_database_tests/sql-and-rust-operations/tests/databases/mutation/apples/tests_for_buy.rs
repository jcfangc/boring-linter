#[test]
fn buy_checks_stock() {
    assert!(orchard::databases::mutation::apples::buy::BUY.contains("AND stock > 0"));
}
