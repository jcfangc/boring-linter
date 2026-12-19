use sqlx::{query as run, PgPool};

pub async fn list(pool: &PgPool) {
    let _ = run("SELECT id FROM apples").fetch_all(pool).await;
}
