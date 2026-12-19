fn build(sql: &str, args: sqlx::postgres::PgArguments) {
    let _ = <sqlx::QueryBuilder<'_, sqlx::Postgres>>::new("SELECT ");
    let _ = <::sqlx::QueryBuilder<sqlx::Postgres>>::with_arguments(sql, args);
    // boring:reason[66] The console builds a statement from a runtime selection of columns.
    let _ = <sqlx::QueryBuilder<sqlx::Postgres>>::new(sql);
    let _ = <other::QueryBuilder<sqlx::Postgres>>::new(sql);
    let _ = <sqlx::QueryBuilder<sqlx::Postgres> as Factory>::new(sql);
    let _ = <Wrapper<sqlx::QueryBuilder<sqlx::Postgres>>>::new(sql);
    let _ = <((::sqlx::QueryBuilder<sqlx::Postgres>))>::new(sql);
    let _ = <(other::QueryBuilder<sqlx::Postgres>)>::new(sql);
}
