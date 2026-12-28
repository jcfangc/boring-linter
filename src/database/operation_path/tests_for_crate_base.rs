use super::crate_base;
use std::path::Path;
const FILE: &str = "member/src/databases/query/books/list.rs";
const PACKAGE: &str = "member/src";
const MANIFEST: &str = "Cargo.toml";
const CONTENT: &str = "[package]\nname = 'src'\nversion = '1.0.0'";

#[test]
fn member_named_src_owns_its_own_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let package = Path::new(PACKAGE);
    std::fs::create_dir_all(dir.path().join(package)).unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(dir.path().join(package).join(MANIFEST)).unwrap(),
        CONTENT.as_bytes(),
    )
    .unwrap();
    assert_eq!(crate_base(dir.path(), Path::new(FILE)), Some(package));
}
proptest::proptest! {
    #[test]
    fn conventional_src_uses_parent_package(name in "store_[a-z]{1,8}") {
        let dir = tempfile::tempdir().unwrap();
        let package = Path::new(&name);
        std::fs::create_dir_all(dir.path().join(package)).unwrap();
        std::fs::write(dir.path().join(package).join(MANIFEST), CONTENT).unwrap();
        let source = package.join("src/databases/query/items/list.rs");
        assert_eq!(crate_base(dir.path(), &source), Some(package));
    }
}
