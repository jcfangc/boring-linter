use orders::databases::mutation::orders::cancel::CANCEL;

#[test]
fn cancellation_checks_the_previous_status() {
    assert!(CANCEL.contains("AND status = 'pending'"));
}
