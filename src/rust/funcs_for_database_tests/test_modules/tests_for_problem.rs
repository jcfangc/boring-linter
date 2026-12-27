//! Unreachable files and inactive declarations both require fixes.
use super::{Evidence, TestModules, TestProblem};
use std::path::Path;
const FILE: &str = "test.rs";
#[test]
fn a_missing_file_is_never_conditionally_exemptible() {
    assert!(matches!(
        TestModules::default().problem(Path::new(FILE)),
        Some(TestProblem::Required(_))
    ));
}
proptest::proptest! {
    #[test]
    fn only_unknown_evidence_permits_confirmation(state in 0..3usize, name in "[a-z]+") {
        let evidence=[Evidence::Absent,Evidence::Unverified,Evidence::Direct][state];
        let graph=TestModules{files:[(name.clone().into(),evidence)].into()};
        let issue=graph.problem(Path::new(&name));
        assert_eq!(issue.is_none(),state==2);
        assert_eq!(matches!(issue,Some(TestProblem::UnverifiedWiring)),state==1);
    }
}
