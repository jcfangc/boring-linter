use super::*;
#[test]
fn test_and_operation_directories_cannot_claim_migration_status() {
    assert!(!is_migration(Path::new("tests/migrations/create.sql")));
    assert!(!is_migration(Path::new(
        "src/databases/query/migrations/find.sql"
    )));
    assert!(!is_migration(Path::new("migrations/group/create.sql")));
    assert!(!is_migration(Path::new("migrations/create.rs")));
}
proptest::proptest! {
    #[test]
    fn direct_sql_under_workspace_member_is_accepted(name in "service_[a-z]{1,10}",ext in "[sS][qQ][lL]") {
        let path = format!("crates/{name}/migrations/create.{ext}");
        assert!(is_migration(Path::new(&path)));
    }
}
