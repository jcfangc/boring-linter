fn load(sql: &str, args: Arguments) {
    let _ = sqlx::query(
        sql,
    );
    let _ = ::sqlx::query_as::<_, Item>(sql);
    let _ = r#sqlx::r#query_scalar(sql);
    let _ = sqlx::query_with(sql, args);
    let _ = sqlx::query_as_with(sql, args);
    let _ = sqlx::query_scalar_with(sql, args);
    let _ = sqlx::raw_sql(sql);
    let _ = sqlx::raw_sql("SELECT 1; SELECT 2;");
    let _ = sqlx::QueryBuilder::<Postgres>::new("SELECT id FROM items");
    let _ = sqlx::QueryBuilder::<Postgres>::with_arguments(sql, args);
}
