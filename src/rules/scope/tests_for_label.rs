//! Machine output and the human-readable catalog share policy names.
use super::*;

#[test]
fn policy_names_are_stable() {
    assert_eq!(ExemptionPolicy::Unavailable.label(), "unavailable");
    assert_eq!(ExemptionPolicy::RepositoryOnly.label(), "repository_only");
    assert_eq!(ExemptionPolicy::SourceScoped.label(), "source_scoped");
    assert_eq!(ExemptionPolicy::FileOnly.label(), "file_only");
}

proptest::proptest! {
    #[test]
    fn serialized_label_agrees(index in 0usize..4) {
        let policy = [ExemptionPolicy::Unavailable, ExemptionPolicy::RepositoryOnly,
            ExemptionPolicy::SourceScoped, ExemptionPolicy::FileOnly][index];
        assert_eq!(serde_json::to_value(policy).unwrap(), policy.label());
    }
}
