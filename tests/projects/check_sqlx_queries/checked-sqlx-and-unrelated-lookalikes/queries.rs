fn load(sql: &str, args: Arguments, id: i64) {
    let _ = sqlx::query!("SELECT id FROM items");
    let _ = sqlx::query_as!(Item, "SELECT id FROM items");
    let _ = sqlx::query_scalar!("SELECT id FROM items");
    let _ = sqlx::query_file!("find.sql");
    let _ = sqlx::query_file_as!(Item, "find.sql");
    let _ = sqlx::query_file_scalar!("find.sql");
    let _ = custom::query_with("SELECT id FROM items", args);
    let _ = custom::query_as_unchecked!(Item, "SELECT id FROM items");
    let _ = custom::raw_sql(sql);
    let _ = custom::QueryBuilder::<Postgres>::new(sql);
    let _ = "sqlx::query_unchecked!(...)";
    // sqlx::query_scalar_unchecked!("SELECT id FROM items");
    let _ = sqlx::query_as!(Item, "SELECT id FROM " + "items WHERE id = $1 FOR UPDATE", id);
    let _ = sqlx::query!("SELECT $1", "SELECT id FROM items FOR SHARE");
}
