//! Verify branch-local imports and conservative joins.
use super::test_support_for_review_literals::check;
const INPUT: &str = "Base = object\nif False:\n    from enum import Enum as Base\nelse:\n    class Plain(Base):\n        timeout = 42";
const FINDINGS: &[usize] = &[6];
#[test]
fn false_arm_does_not_rebind_the_else_base() {
    check(INPUT, FINDINGS);
}
proptest::proptest! {
    #[test]
    fn agreeing_branches_preserve_enum_evidence(name in "Base[a-z]{1,10}",same in proptest::bool::ANY) {
        let alternative=if same{format!("from enum import Enum as {name}")}else{format!("{name} = object")};
        let source=format!("if enabled:\n    from enum import Enum as {name}\nelse:\n    {alternative}\nclass Mode({name}):\n    timeout = 42");
        let wanted:&[usize]=if same{&[]}else{FINDINGS};
        check(&source,wanted);
    }
}
