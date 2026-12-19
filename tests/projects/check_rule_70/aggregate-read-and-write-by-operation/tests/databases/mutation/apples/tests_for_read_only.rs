#[test]
fn verifies() {
    let _ = sqlx::query!("SELECT id FROM apples");
}
