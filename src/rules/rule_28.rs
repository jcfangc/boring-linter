//! Python property test review.

pub(super) const RULE: super::Rule = rule! {
    number: 28,
    code: "PYTHON_PROPERTY_TEST_REVIEW",
    title: "Python property test review",
    requirements: "Decide which invariants need property tests and use Hypothesis where needed. Record the decision with exempt 28 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "src/funcs_for_check_cli.rs",
    ],
    source_check: None,
};
