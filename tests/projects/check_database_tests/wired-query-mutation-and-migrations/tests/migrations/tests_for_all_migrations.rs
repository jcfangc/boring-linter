#[cfg(test)]
mod schema {
    #[test]
    fn both_tables_declare_keys() {
        let migrations = [
            include_str!("../../migrations/0001_create_apples.sql"),
            include_str!("../../migrations/0002_create_purchases.sql"),
        ];
        assert!(migrations.iter().all(|sql| sql.contains("PRIMARY KEY")));
    }
}
