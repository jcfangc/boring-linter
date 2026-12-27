//! Match complete path components and direct children.
use super::{Path, migration_owner};
#[test]
fn nested_files_and_fixture_crates_are_excluded() {
    assert_eq!(migration_owner(Path::new("migrations/docs/a.sql")), None);
    assert_eq!(
        migration_owner(Path::new("tests/foo/migrations/a.sql")),
        None
    );
}
proptest::proptest! {
    #[test]
    fn similar_directory_names_remain_visible(name in "tests[a-z]{1,10}"){
        let path=format!("{name}/migrations/old.SQL");
        proptest::prop_assert_eq!(migration_owner(Path::new(&path)),Some(Path::new(&name)));
    }
}
