use super::*;
#[test]
fn queries_never_create_mutation_groups() {
    assert!(
        OperationKinds::new(true)
            .mutation(Path::new("src/databases/query/apples/save.sql"))
            .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn only_extensions_are_removed(stem in "save[.][a-z]{1,9}") {
        let mut groups = OperationKinds::new(true);
        let path = format!("src/databases/mutation/apples/{stem}");
        groups.unknown(Path::new(&format!("{path}.rs")));
        assert!(groups.mutation(Path::new(&format!("{path}.sql"))).unwrap().unknown);
        assert!(!groups.mutation(Path::new("src/databases/mutation/apples/save.sql")).unwrap().unknown);
    }
}
