fn clear(dynamic: &str) {
    sqlx::query_file!("src/databases/mutation/orders/clear.sql");
    sqlx::query!(
        "DELETE FROM orders " + "WHERE cancelled"
    );
    sqlx::query(concat!("UPDATE orders ", "SET active = false WHERE expired"));
    sqlx::raw_sql(r#"
        DELETE FROM orders WHERE closed;
        DELETE FROM orders WHERE expired;
    "#);
    sqlx::query!(
        // boring:reason[84] The cleanup reports a total and zero is valid.
        "DELETE FROM orders WHERE archived"
    );
    sqlx::query!("UPDATE orders SET paid = true WHERE id = $1 RETURNING id", 1);
    sqlx::query(dynamic);
    let _ = "DELETE FROM orders";
}
