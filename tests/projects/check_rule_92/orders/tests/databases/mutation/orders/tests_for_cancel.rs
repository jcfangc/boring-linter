use orders::databases::mutation::orders::cancel::CANCEL;

#[test]
fn cancellation_returns_the_order_id() {
    assert!(CANCEL.contains("RETURNING id"));
}
