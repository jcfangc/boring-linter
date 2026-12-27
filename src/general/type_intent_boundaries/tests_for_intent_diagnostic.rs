use super::intent_diagnostic;
use std::path::Path;
const FILE: &str = "logic.rs";
const RULE: &str = "RUST_INTENT_COMMENT";
const FIRST: usize = 1;
#[test]
fn missing_intent_requires_review() {
    let report = intent_diagnostic(Path::new(FILE), FIRST, RULE);
    assert!(matches!(report.severity, crate::Severity::Review));
    assert!(report.exemption_reason.is_none());
}
proptest::proptest! {
    #[test]
    fn diagnostic_belongs_to_boundary(line in 1usize..=usize::MAX) {
        let report = intent_diagnostic(Path::new(FILE), line, RULE);
        assert_eq!(report.line, line);
        assert_eq!(report.rule, RULE);
        assert_eq!(report.path, Path::new(FILE));
    }
}
