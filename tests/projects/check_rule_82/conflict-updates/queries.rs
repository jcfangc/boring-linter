fn save(dynamic: &str) {
    sqlx::query!(
        "INSERT INTO stock VALUES (1, 1) " + "ON CONFLICT (id) DO UPDATE SET quantity = 1"
    );
    sqlx::query(concat!("INSERT INTO stock VALUES (2, 2) ", "ON CONFLICT (id) DO UPDATE SET quantity = 2"));
    sqlx::raw_sql(r#"
        INSERT INTO stock VALUES (3, 3) ON CONFLICT (id) DO UPDATE SET quantity = 3;
        INSERT INTO stock VALUES (4, 4) ON CONFLICT (id) DO UPDATE SET quantity = 4;
    "#);
    // boring:reason[82] The last known quantity is a replaceable projection.
    sqlx::query!("INSERT INTO stock VALUES (5, 5) ON CONFLICT (id) DO UPDATE SET quantity = 5");
    sqlx::query(
        // boring:reason[82] This cache is rebuilt from the immutable ledger.
        "INSERT INTO stock VALUES (6, 6) ON CONFLICT (id) DO UPDATE SET quantity = 6"
    );
    sqlx::query_file!("src/databases/query/stock/save.SQL");
    sqlx::query(include_str!("src/databases/query/stock/save.SQL"));
    sqlx::query(dynamic);
    sqlx::query!("SELECT $1", "INSERT INTO stock VALUES (7, 7) ON CONFLICT (id) DO UPDATE SET quantity = 7");
}
