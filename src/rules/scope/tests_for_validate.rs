//! Rule policies constrain both new approvals and records read from the lock.
use super::*;

#[test]
fn repository_has_no_file_authority() {
    let scope = ExemptionScope::Repository;
    assert!(scope.validate(ExemptionPolicy::RepositoryOnly));
    assert!(scope.validate(ExemptionPolicy::SourceScoped));
    assert!(!scope.validate(ExemptionPolicy::FileOnly));
    assert!(!scope.validate(ExemptionPolicy::Unavailable));
}

proptest::proptest! {
    #[test]
    fn source_policies_reject_parent_traversal(name in "[a-z]{1,16}", escape in proptest::bool::ANY) {
        let path = if escape { Path::new("..").join(name) } else { PathBuf::from(name) };
        let file = ExemptionScope::File(path.clone());
        let directory = ExemptionScope::Directory(path);
        assert_eq!(file.validate(ExemptionPolicy::FileOnly), !escape);
        assert_eq!(file.validate(ExemptionPolicy::SourceScoped), !escape);
        assert_eq!(directory.validate(ExemptionPolicy::SourceScoped), !escape);
        assert!(!directory.validate(ExemptionPolicy::FileOnly));
        assert!(!directory.validate(ExemptionPolicy::RepositoryOnly));
        assert!(!file.validate(ExemptionPolicy::Unavailable));
    }
}
