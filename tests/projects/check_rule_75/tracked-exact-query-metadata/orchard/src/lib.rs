fn find() {
    let _ = sqlx::query_file_as!(Row, "src/find.sql");
    let _ = sqlx::query!("SELECT " + "1");
    let _ = sqlx::query("SELECT runtime");
    let _ = sqlx::query(include_str!("runtime.sql"));
    let _ = sqlx::query_file_scalar!("src/missing.sql");
    let _ = sqlx::query_scalar_unchecked!("SELECT 1");
}
