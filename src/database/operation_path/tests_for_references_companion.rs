use super::*;
const SIBLING: &str = "nested/run.sql";
const ROOT: &str = ".";
const SOURCE: &str = "nested/run.rs";
const REF: &str = "run.sql";
#[test]
fn require_discovered_sibling() {
    let reference = SqlxFileReference::SourceRelative(REF.into());
    // boring:reason[24] One discovered SQL sibling establishes exact membership.
    let paths = HashSet::from([Path::new(SIBLING)]);
    assert!(references_companion(
        Path::new(ROOT),
        Path::new(SOURCE),
        &reference,
        &paths
    ));
}
proptest::proptest! {
    #[test]
    fn same_stem_in_subdirectory_is_not_a_companion(dir in "dir_[a-z]{1,10}") {
        let reference = SqlxFileReference::SourceRelative(format!("{dir}/run.sql"));
        let other = format!("nested/{dir}/run.sql");
        let paths = HashSet::from([Path::new(&other)]);
        assert!(!references_companion(Path::new(ROOT), Path::new(SOURCE), &reference, &paths));
    }
}
