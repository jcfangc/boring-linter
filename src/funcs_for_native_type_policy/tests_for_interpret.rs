//! A failed process cannot provide evidence for a policy exemption.
use super::{Policy, interpret};
const ROOT: &str = "custom.toml";
const SAMPLE: Policy = Policy {
    number: 123,
    extension: "demo",
    language: "python",
    configs: &[ROOT],
    rule: "CUSTOM",
    remedy: "Enable sample diagnostic.",
};
const DETAIL: &str = "missing control";
const EMPTY: &str = "";
const EXPECTED_STATUS: i32 = 3;

#[test]
fn comparison_needs_evidence() {
    assert!(interpret(&SAMPLE, ROOT, Some(3), EMPTY).is_err());
    assert!(interpret(&SAMPLE, ROOT, None, DETAIL).is_err());
    let policy = &SAMPLE;
    let result = interpret(policy, ROOT, Some(EXPECTED_STATUS), DETAIL).unwrap();
    let finding = result.finding.unwrap();
    assert_eq!(finding.cause, DETAIL);
    assert_eq!(finding.rule, "CUSTOM");
    assert_eq!(finding.path, std::path::Path::new("custom.toml"));
    assert_eq!(result.number, 123);
}
proptest::proptest! {
    #[test]
    fn only_success_or_comparator_codes_are_accepted(code in 0i32..256){
        let result = interpret(&SAMPLE, ROOT, Some(code), DETAIL);
        proptest::prop_assert_eq!(result.is_ok(), code==0 || code==3);
        if let Ok(outcome)=result {
            proptest::prop_assert_eq!(outcome.finding.is_some(), code==3);
        }
    }
}
