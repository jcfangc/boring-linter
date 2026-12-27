use super::*;
const ROOT: &str = ".";
const SOURCE: &str = "nested/run.rs";
const REF: &str = "./run.sql";
#[test]
fn current_directory_is_transparent() {
    let reference = SqlxFileReference::SourceRelative(REF.into());
    assert_eq!(
        resolve_reference(Path::new(ROOT), Path::new(SOURCE), &reference).as_deref(),
        Some(Path::new("nested/run.sql"))
    );
}
proptest::proptest! {
    #[test]
    fn reject_parent_components_even_if_paths_cancel(name in "dir_[a-z]{1,10}") {
        let reference = SqlxFileReference::SourceRelative(format!("{name}/../run.sql"));
        assert!(resolve_reference(Path::new(ROOT), Path::new(SOURCE), &reference).is_none());
    }
}
