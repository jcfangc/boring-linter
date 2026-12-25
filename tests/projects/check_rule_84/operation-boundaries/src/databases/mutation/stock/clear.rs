fn clear() {
    sqlx::query!("DELETE FROM stock WHERE expired");
}
