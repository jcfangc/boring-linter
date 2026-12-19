#[test]
fn seed() {
    let _ = sqlx::query!("INSERT INTO apples (id) VALUES (1)");
}
