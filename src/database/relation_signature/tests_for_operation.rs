use super::{test_support_for_operation::*, *};
#[test]
fn companions_share_one_operation() {
    let example = Example::default();
    let mut groups = RelationSignatures::new(true, true);
    groups
        .operation(Path::new(example.sql_path))
        .unwrap()
        .incomplete = true;
    assert!(
        groups
            .operation(Path::new(example.rust_path))
            .unwrap()
            .incomplete
    );
    assert!(
        groups
            .operation(Path::new("tests/databases/query/apples/read.rs"))
            .is_none()
    );
    // boring:reason[51] Successive path lookups need mutable access to the same group registry.
}

proptest::proptest! {
    #[test]
    fn distinct_stems_stay_separate(suffix in "[a-z]{1,9}") {
        let example = Example::default();
        let path = format!("src/databases/query/apples/read_{suffix}.sql");
        let mut groups = RelationSignatures::new(true, true);
        groups.unknown(Path::new(example.sql_path));
        assert!(!groups.operation(Path::new(&path)).unwrap().incomplete);
    }
}
