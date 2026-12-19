fn load() {
    let _ = sqlx::query_unchecked!(
        "CREATE TABLE purchases (id bigint)"
    );
    let _ = ::sqlx::query_as_unchecked!(Item, "SELECT id FROM items FOR UPDATE");
    let _ = r#sqlx::r#query_scalar_unchecked!("SELECT id FROM items FOR SHARE");
    let _ = sqlx::query_file_unchecked!("find.sql");
    let _ = sqlx::query_file_as_unchecked!(Item, "find.sql");
    let _ = sqlx::query_file_scalar_unchecked!("find.sql");
}
