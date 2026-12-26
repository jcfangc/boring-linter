fn report(dynamic: &str) {
    sqlx::query_file!("reports/monthly.sql");
    sqlx::query!(
        "WITH ready AS MATERIALIZED "
            + "(SELECT id FROM shipments WHERE ready) SELECT id FROM ready"
    );
    sqlx::query(concat!(
        "CREATE TEMP TABLE pending ",
        "AS SELECT id FROM shipments"
    ));
    sqlx::raw_sql(
        r#"
            -- boring:reason[86] Reuse these IDs to print the manifest.
            SELECT id INTO TEMP picked FROM shipments;
            SELECT id INTO TEMP sent FROM dispatch_log;
        "#,
    );
    sqlx::query!(
        // boring:reason[86] Both audit passes must read the same shipment list.
        "CREATE TABLE audit.manifest AS SELECT id FROM shipments"
    );
    sqlx::query(dynamic);
    let _ = "SELECT id INTO TEMP sent FROM dispatch_log";
}
