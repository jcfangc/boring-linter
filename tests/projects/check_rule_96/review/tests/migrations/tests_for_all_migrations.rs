#[sqlx::test(migrations = false)]
async fn empty_database(pool: TestPool) {}

#[sqlx::test]
fn synchronous(pool: TestPool) {}

// boring:reason[72] The test runner starts PostgreSQL.
#[async_std::test]
async fn runner_only() {}
