use super::domain_wrappers;
use std::fs;
const MANIFEST: &str = "Cargo.toml";
const SRC: &str = "src";
const LIB: &str = "src/lib.rs";
const PACKAGE: &str = include_str!(
    "../../../tests/projects/check_rust_single_domain/review-direct-domain-wrapper-in-cargo-entry/Cargo.toml"
);
const ENTRY: &str = include_str!(
    "../../../tests/projects/check_rust_single_domain/review-direct-domain-wrapper-in-cargo-entry/src/lib.rs"
);
#[test]
fn nested_wrapper_is_not_an_entry() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join(SRC)).unwrap();
    std::io::Write::write_all(
        &mut fs::File::create_new(root.join(MANIFEST)).unwrap(),
        PACKAGE.as_bytes(),
    )
    .unwrap();
    std::io::Write::write_all(
        &mut fs::File::create_new(root.join(LIB)).unwrap(),
        ENTRY.as_bytes(),
    )
    .unwrap();
    let reports = domain_wrappers(&root.join(MANIFEST)).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].name, "domain_catalog");
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn reports_unescaped_entry_name(name in "[a-z]{1,10}", offset in 0usize..8) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join(SRC)).unwrap();
        fs::write(root.join(MANIFEST), PACKAGE).unwrap();
        let source = format!("{}mod r#domain_{name} {{}}", "\n".repeat(offset));
        fs::write(root.join(LIB), source).unwrap();
        let reports = domain_wrappers(&root.join(MANIFEST)).unwrap();
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].name, format!("domain_{name}"));
        assert_eq!(reports[0].line, offset + 1);
    }
}
