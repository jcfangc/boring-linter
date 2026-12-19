fn find() {
    let _ = sqlx::query(include_str!("other.sql"));
}
