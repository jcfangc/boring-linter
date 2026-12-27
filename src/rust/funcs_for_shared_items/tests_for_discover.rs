//! Cargo package renames are normalized once per target.
use super::test_support_for_check_shared_items::*;
use super::*;
const OTHER: &str = "other";
const ALIAS: &str = "renamed-macro";

#[test]
fn similarly_renamed_packages_do_not_count() {
    let unrelated = CargoDependency {
        name: OTHER.into(),
        ..package(ALIAS)
    };
    assert!(Thiserror::discover(&[unrelated]).aliases.is_empty());
}

proptest::proptest! {
    #[test]
    fn normalizes_crate_names_and_preserves_local_boundaries(name in "pkg[a-z-]{1,12}") {
        let path = Path::new("/workspace").join(&name);
        let dep = CargoDependency {
            path: Some(path.clone()),
            ..package(&name)
        };
        let discovered = Thiserror::discover(&[dep]);
        assert!(discovered.aliases.contains(&name.replace('-', "_")));
        assert_eq!(discovered.local_roots, [format!("{}/", file_uri(&path))]);
    }
}
