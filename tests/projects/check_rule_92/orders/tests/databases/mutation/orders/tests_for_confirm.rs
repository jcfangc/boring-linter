use orders::databases::mutation::orders::confirm::CONFIRM;

#[test]
fn confirmation_returns_the_order_id() {
    assert!(CONFIRM.contains("RETURNING id"));
}
