fn run(args: Arguments) {
    let _ = sqlx::query_with("CREATE TABLE basket (id bigint)", args);
    let _ = ::sqlx::query_as_with::<_, Item, _>("SELECT id FROM items", args);
    let _ = r#sqlx::r#query_scalar_with("SELECT count(*) FROM items", args);
    let _ = sqlx::query(
        concat!("CREATE TABLE ", r#"receipt (id bigint)"#, " ;"),
    );
    let _ = sqlx::query_as::<_, Item>(
        include_str!("find.sql"),
    );
    let _ = sqlx::query_scalar(concat!("SELECT ", "count(*) FROM items"));
}
