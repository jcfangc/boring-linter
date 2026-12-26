fn install(dynamic: &str) {
    sqlx::query!(
        "CREATE RULE protect_order_history AS ON DELETE TO audit.history " + "DO INSTEAD NOTHING"
    );
    sqlx::query(concat!(
        "CREATE TRIGGER log_order AFTER INSERT ON orders ",
        "FOR EACH ROW EXECUTE FUNCTION record_order()"
    ));
    sqlx::raw_sql(
        r#"
        -- boring:reason[87] Only Rust comments can explain this argument.
        CREATE OR REPLACE RULE keep AS ON DELETE TO history DO INSTEAD NOTHING;
        CREATE OR REPLACE RULE keep AS ON DELETE TO history DO INSTEAD NOTHING;
        "#,
    );
    sqlx::query(
        // boring:reason[87] Every writer must keep the append-only history intact.
        "CREATE RULE keep AS ON DELETE TO history DO INSTEAD NOTHING",
    );
    sqlx::query_file!("migrations/0001_audit.sql");
    sqlx::query(include_str!("migrations/0001_audit.sql"));
    sqlx::query(dynamic);
    sqlx::query!(
        "SELECT $1",
        "CREATE RULE keep AS ON DELETE TO history DO INSTEAD NOTHING"
    );
}
