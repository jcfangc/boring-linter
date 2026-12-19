use orchard::databases::mutation::apples__purchases::buy_apple::BUY;

#[test]
fn purchase_records_the_price() {
    assert!(BUY.contains("id, price FROM sold"));
}
