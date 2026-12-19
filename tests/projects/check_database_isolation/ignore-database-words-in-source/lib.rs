extern crate unrelated as sqlx;
// #[sqlx::test]
// let rows = sqlx::query(sql);
pub const EXAMPLE: &str = r#"#[sqlx::test] fn example() { sqlx::query("SELECT 1"); }"#;
