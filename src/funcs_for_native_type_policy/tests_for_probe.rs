//! Invalid snapshot paths must stop the probe before project policy is evaluated.
use super::{Policy, probe};
const ROOT: &str = "custom.toml";
const SAMPLE: Policy = Policy {
    number: 123,
    extension: "demo",
    language: "python",
    configs: &[ROOT],
    rule: "CUSTOM",
    remedy: "Enable sample diagnostic.",
};
#[test]
fn a_regular_file_cannot_be_the_project_root() {
    let file = tempfile::NamedTempFile::new().unwrap();
    assert!(probe(file.path(), &SAMPLE, ROOT, &[]).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn missing_roots_preserve_launch_errors(name in "[a-z]{1,14}"){
        let temp = tempfile::tempdir().unwrap();
        let error=probe(&temp.path().join(name), &SAMPLE, ROOT, &[]).err().unwrap();
        proptest::prop_assert_eq!(error.kind(),std::io::ErrorKind::NotFound);
    }
}
