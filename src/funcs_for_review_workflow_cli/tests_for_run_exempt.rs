//! Omitted scope must fail before a lock file is opened.
use super::{ExemptArgs, ScopeArgs, run_exempt};
const RULE: u16 = 1;
#[test]
fn even_a_repository_only_rule_needs_a_selector() {
    let args = ExemptArgs {
        number: RULE,
        scope: ScopeArgs {
            repository: false,
            directory: None,
            file: None,
        },
        reason: Default::default(),
        fingerprint: None,
    };
    assert!(
        run_exempt(args)
            .unwrap_err()
            .to_string()
            .contains("--repository")
    );
}
proptest::proptest! {
    #[test]
    fn a_reason_and_digest_cannot_infer_scope(reason in "[a-z]{1,15}", number in 1..100u16){
        let args=ExemptArgs{number,scope:ScopeArgs{repository:false,directory:None,file:None},reason,fingerprint:Some("a".repeat(64))};
        let error=run_exempt(args).unwrap_err();
        proptest::prop_assert!(error.to_string().contains("--directory"));
    }
}
