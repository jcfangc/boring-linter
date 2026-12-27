//! Approval order must not change the reason displayed for a finding.
use super::test_support_for_exemption_policy::*;
use super::*;
use crate::rules::ExemptionScope;

const REASON: &str = "This fixture intentionally uses a literal.";
const ROOT: &str = "project";
const OUTSIDE: &str = "../sibling/src.rs";
const LOCAL: &str = "The on-disk format requires this literal.";

#[test]
fn traversal_cannot_inherit_a_repository_approval() {
    let entry = record(NUMBER, ExemptionScope::Repository, REASON);
    let root = Path::new(ROOT);
    let result = apply_exemption(finding(Path::new(OUTSIDE)), &[&entry], root, Some(root));
    assert!(matches!(result.severity, Severity::Review));
    assert_eq!(result.exemption_reason, None);
}

proptest::proptest! {
    #[test]
    fn nearest_reason_is_independent_of_lock_order(name in "[a-z]{1,16}", reverse in proptest::bool::ANY, local in proptest::bool::ANY) {
        let root = Path::new(ROOT);
        let path = Path::new(&name).join("lib.rs");
        let global = record(NUMBER, ExemptionScope::Repository, REASON);
        let target = if local {path.clone()} else {path.with_extension("txt")};
        let file = record(NUMBER, ExemptionScope::File(target), LOCAL);
        let entries = if reverse { [&file, &global] } else { [&global, &file] };
        let result = apply_exemption(finding(&path), &entries, root, Some(root));
        assert!(matches!(result.severity, Severity::Exempt));
        assert_eq!(result.exemption_reason, Some(if local {LOCAL} else {REASON}));
    }
}
