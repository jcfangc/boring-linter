//! Root migrations are independent of Cargo and nested ones require a sibling manifest.
use super::{Path, migration_file};
#[test]
fn root_short_circuits_manifest_probe() {
    assert!(migration_file(
        Path::new("migrations/a.sql"),
        |_| unreachable!()
    ));
}
proptest::proptest! {
    #[test]
    fn check_manifest_at_the_immediate_owner(name in "crate_[a-z]{1,9}",present in proptest::bool::ANY){
        let file=format!("crates/{name}/migrations/new.sql");
        let manifest=format!("crates/{name}/Cargo.toml");
        let selected=migration_file(Path::new(&file),|path|path==Path::new(&manifest) && present);
        proptest::prop_assert_eq!(selected,present);
    }
}
