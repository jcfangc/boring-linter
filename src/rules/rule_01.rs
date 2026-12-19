//! Reviewer requirements need an explicit repository decision.

pub(super) const RULE: super::Rule = rule! {
    number: 1,
    code: "REVIEWER_REQUIREMENTS",
    title: "Reviewer requirements need an explicit repository decision.",
    requirements: "Record how the repository specifies review and re-review, reviewer configuration, session reuse, and read-only access.",
    policy: RepositoryOnly,
    sources: [],
    source_check: None,
};
