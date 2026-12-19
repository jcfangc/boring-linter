fn load(sql: &str) {
    let _ = sqlx::query!( "SELECT id FROM items" );
    let _ = sqlx::query_file_as!(Item, "all.sql");
    let _ = sqlx::query(sql);
    let _ = custom::query("uses an unrelated function");
}
