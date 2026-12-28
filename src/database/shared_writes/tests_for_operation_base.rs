use super::operation_base;
use std::path::Path;
const SOURCE: &str = "member/src";
const MANIFEST: &str = "Cargo.toml";
const CONTENT: &str = "[workspace]";
#[test]
fn manifest_preserves_a_package_named_src() {
    let dir = tempfile::tempdir().unwrap();
    let base = Path::new(SOURCE);
    let package = dir.path().join(base);
    std::fs::create_dir_all(&package).unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(package.join(MANIFEST)).unwrap(),
        CONTENT.as_bytes(),
    )
    .unwrap();
    assert_eq!(operation_base(Some(dir.path()), base), base);
}
proptest::proptest! {
    #[test]
    fn ordinary_source_directory_joins_package(name in "member_[a-z]{1,10}") {
        let dir = tempfile::tempdir().unwrap();
        let package = Path::new(&name);
        let base = package.join("src");
        std::fs::create_dir_all(dir.path().join(&base)).unwrap();
        assert_eq!(operation_base(None, &base), base);
        assert_eq!(operation_base(Some(dir.path()), &base), package);
    }
}
