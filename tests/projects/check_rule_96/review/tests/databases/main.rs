#[test]
fn shared() {}

#[sqlx::test]
async fn runtime_only() {}

#[sqlx::test]
async fn pooled(pool: sqlx::PgPool) {}

#[sqlx::test]
async fn connection(conn: sqlx::pool::PoolConnection<sqlx::Postgres>) {}

#[sqlx::test]
async fn configured(options: PgPoolOptions, connect: PgConnectOptions) {}

fn helper() {}

mod nested {
    // boring:reason[96] The runner creates a fresh database for this test.
    #[tokio::test]
    async fn external() {}

    #[tokio::test]
    async fn unexplained() {}
}
