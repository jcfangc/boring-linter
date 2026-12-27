//! Reporting filters must not hide conflicting owners from discovery.
use super::{DatabaseTestReview, TestPackages, Worktree, check_package};
use std::path::PathBuf;
const OWNER: &str = "databases/query/a/find.rs";
const ALSO: &str = "src/databases/query/a/find.rs";

#[test]
fn selection_limits_reporting_but_preserves_ambiguity() {
    let tree = Worktree {
        root: Default::default(),
        sources: [OWNER.into(), ALSO.into()].into(),
    };
    let base = PathBuf::new();
    let mut packages = TestPackages::new();
    packages.insert(base.clone(), None);
    let selected = [OWNER.into()].into();
    let mut report = DatabaseTestReview::default();
    check_package(
        &tree,
        &base,
        &packages,
        false,
        Some(&selected),
        &[],
        &mut report,
    )
    .unwrap();
    assert_eq!(report.findings.len(), 1);
    assert!(report.findings[0].cause.contains("Multiple sources"));
    assert_eq!(report.findings[0].path, PathBuf::from(OWNER));
    // boring:reason[51] The constructed package map supplies the borrowed base until reporting populates the asserted result.
}

proptest::proptest! {
    #[test]
    fn rules_limit_missing_test_reports(rule in 61u16..=63,count in 1..8usize) {
        let tree=Worktree {root:Default::default(),sources:(0..count).map(|i|format!("migrations/{i}.sql").into()).collect()};
        let base=PathBuf::new();
        let packages=[(base.clone(),None)].into();
        let mut report=DatabaseTestReview::default();
        check_package(&tree,&base,&packages,true,None,&[rule],&mut report).unwrap();
        let expected=match rule {62=>count,63=>1,_=>0};
        assert_eq!(report.findings.len(),expected);
        assert_eq!(report.enabled.contains(&rule),expected>0);
    }
}
