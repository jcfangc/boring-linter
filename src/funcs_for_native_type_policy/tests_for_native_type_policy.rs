//! Automatic discovery needs both a language configuration and matching input.
use super::{Path, native_type_policy};
const PYTHON: &str = "example.py";
const MANIFEST: &str = "Cargo.toml";
#[test]
fn rust_configuration_does_not_activate_a_python_probe() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::File::create_new(temp.path().join(MANIFEST)).unwrap();
    assert!(
        native_type_policy(temp.path(), &[Path::new(PYTHON)], &[])
            .unwrap()
            .is_empty()
    );
}
proptest::proptest! {
    #[test]
    fn explicit_rules_do_not_require_discovery(rule in 0u16..100){
        let temp=tempfile::tempdir().unwrap();
        let missing=temp.path().join("absent");
        let result=native_type_policy(&missing, &[], &[rule]);
        proptest::prop_assert_eq!(result.is_err(),matches!(rule,10|11));
    }
}
