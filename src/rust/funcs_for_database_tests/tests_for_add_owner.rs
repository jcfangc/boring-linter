//! Only Rust and SQL companions may collapse onto a single diagnostic.
use super::{MIGRATION, OPERATION, Pair, add_owner};
use std::path::Path;
const FIRST: &str = "1_a.up.sql";
const SECOND: &str = "1_a_up.sql";
#[test]
fn colliding_migration_names_stay_ambiguous() {
    let mut pair = Pair::default();
    add_owner(&mut pair, MIGRATION, Path::new(FIRST));
    add_owner(&mut pair, MIGRATION, Path::new(SECOND));
    assert_eq!(pair.owners.len(), 2);
    // boring:reason[51] The second insertion must see the first before the collision can be observed.
}
proptest::proptest! {
    #[test]
    fn rust_is_canonical_in_either_order(stem in "[a-z]+",reverse in proptest::bool::ANY) {
        let rust = std::path::PathBuf::from(format!("{stem}.rs"));
        let sql = rust.with_extension("sql");
        let mut pair = Pair::default();
        let order = if reverse { [&sql,&rust] } else { [&rust,&sql] };
        for source in order { add_owner(&mut pair,OPERATION,source); }
        assert_eq!(pair.owners,[rust]);
    }
}
