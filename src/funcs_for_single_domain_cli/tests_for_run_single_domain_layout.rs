//! Never emit a clean layout report for an unresolvable package.
use super::*;
const MANIFEST: &str = "Cargo.toml";
#[test]
fn missing_manifest_fails() {
    let dir = tempfile::tempdir().unwrap();
    assert!(run_single_domain_layout(&dir.path().join(MANIFEST), Format::Json).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn malformed_manifest_fails_in_both_formats(key in "[a-z]{1,12}",json in proptest::bool::ANY){
        let dir=tempfile::tempdir().unwrap();
        let manifest=dir.path().join(MANIFEST);
        std::fs::write(&manifest,format!("[package]\n{key} = [")).unwrap();
        let format=if json{Format::Json}else{Format::Human};
        assert!(run_single_domain_layout(&manifest,format).is_err());
    }
}
