//! Exercise guarded writes in throwaway repositories and inspect the resulting bytes.
use super::{ExemptionScope, record_exemption, select_rule};
const RULE: u16 = 1;
const FILE: &str = "src/example.rs";
const REASON: &str = "Review instructions are documented";
#[test]
fn invalid_scope_cannot_create_a_lock() {
    let root = tempfile::tempdir().unwrap();
    let rule = select_rule(RULE).unwrap();
    assert!(
        record_exemption(
            root.path(),
            rule,
            ExemptionScope::File(FILE.into()),
            REASON,
            None
        )
        .is_err()
    );
    assert_eq!(root.path().read_dir().unwrap().count(), 0);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn repeated_and_conflicting_reasons_preserve_lock_bytes(reason in "[a-z]{1,12}"){
        let root=tempfile::tempdir().unwrap();
        let path=root.path();
        let result=std::process::Command::new("git").current_dir(path).args(["init","-q"]).output().unwrap();
        proptest::prop_assert!(result.status.success());
        let rule=select_rule(RULE).unwrap();
        let write=|why:&str|record_exemption(path,rule,ExemptionScope::Repository,why,None);
        write(&reason).unwrap();
        let lock=path.join("boring.lock");
        let before=std::fs::read(&lock).unwrap();
        write(&reason).unwrap();
        proptest::prop_assert!(write(REASON).is_err());
        proptest::prop_assert_eq!(std::fs::read(lock).unwrap(),before);
    }
}
