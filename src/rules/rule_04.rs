//! Commit message checking needs an explicit repository decision.

pub(super) const RULE: super::Rule = rule! {
    number: 4,
    code: "COMMIT_MESSAGE_REQUIREMENTS",
    title: "Commit message checking needs an explicit repository decision.",
    requirements: "Configure the project's commit-msg hook to check that Abstraction:, Algorithm:, Organization:, and Invariant: each occur once in order with non-empty content.",
    policy: RepositoryOnly,
    sources: [],
    source_check: None,
};
