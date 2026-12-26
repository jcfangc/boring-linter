use orders::databases::mutation::orders::confirm::CONFIRM;

#[cfg(test)]
#[test]
fn confirmation_checks_the_previous_status() {
    assert!(CONFIRM.contains("AND status = 'pending'"));
}
