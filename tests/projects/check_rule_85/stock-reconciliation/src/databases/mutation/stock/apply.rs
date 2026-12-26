fn reconcile(dynamic: &str) {
    sqlx::query_file!("src/databases/mutation/stock/apply.sql", 1, 2);
    sqlx::query!(
        "UPDATE stock SET count = $2 " + "WHERE id = $1 RETURNING count", 1, 2
    );
    sqlx::query(concat!("DELETE FROM stock ", "WHERE retired RETURNING id"));
    sqlx::raw_sql(r#"
        -- boring:reason[85] Inside a SQL string, not a Rust reason.
        DELETE FROM stock WHERE retired;
        DELETE FROM stock WHERE recalled;
    "#);
    sqlx::query!(
        // boring:reason[85] Deduct this shipment from its SKU alone.
        "UPDATE stock SET count = count - $2 WHERE id = $1 RETURNING count", 1, 2
    );
    sqlx::raw_sql("TRUNCATE stock_feed");
    sqlx::query(dynamic);
    let _ = "DELETE FROM stock";
}
