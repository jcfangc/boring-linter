//! Intent-to-add is not evidence for an empty migration.
use super::{
    Path, index_entries,
    test_support_for_check_migration_history::{repository, run},
};
const FILE: &str = "migrations/new.sql";
const ADD: &[&str] = &["add", "-N", FILE];
#[test]
fn intent_to_add_is_not_a_resolved_blob() {
    let temp = repository();
    std::fs::File::create_new(temp.path().join(FILE)).unwrap();
    run(temp.path(), ADD);
    assert!(
        !index_entries(temp.path(), temp.path())
            .unwrap()
            .contains_key(Path::new(FILE))
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(5))]
    #[test]
    fn real_empty_blobs_survive_the_placeholder_filter(name in "[a-z]{1,8}"){
        let temp=repository();
        let file=format!("migrations/new-{name}.sql");
        std::fs::File::create(temp.path().join(&file)).unwrap();
        run(temp.path(),&["add",&file]);
        let entries=index_entries(temp.path(),temp.path()).unwrap();
        proptest::prop_assert!(entries.contains_key(Path::new(&file)));
    }
}
