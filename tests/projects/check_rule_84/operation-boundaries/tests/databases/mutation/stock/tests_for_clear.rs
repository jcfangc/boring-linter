fn reset() {
    sqlx::query!("DELETE FROM stock");
}
