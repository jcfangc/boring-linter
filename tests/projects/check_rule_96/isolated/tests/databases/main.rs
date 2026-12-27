use sqlx::PgPool;

async fn record_event(pool: PgPool) -> sqlx::Result<()> {
    // Both tests create the same permanent table and insert the same key.
    let database: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await?;
    println!("isolated database = {database}");
    sqlx::query("CREATE TABLE events (id integer PRIMARY KEY)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO events VALUES (1)")
        .execute(&pool)
        .await?;
    Ok(())
}

#[sqlx::test]
async fn original(pool: PgPool) -> sqlx::Result<()> {
    record_event(pool).await
}

#[sqlx::test(migrations = false)]
async fn replay(pool: sqlx::PgPool) -> sqlx::Result<()> {
    record_event(pool).await
}
