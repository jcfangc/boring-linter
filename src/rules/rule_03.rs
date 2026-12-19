//! Review of the staged change needs an explicit repository decision.

pub(super) const RULE: super::Rule = rule! {
    number: 3,
    code: "COMMIT_REVIEW_REQUIREMENTS",
    title: "Review of the staged change needs an explicit repository decision.",
    requirements: "Before committing, have the AI request independent review of git diff --cached for one work unit. Commit only after PASS on the same staged change. Stop and report BLOCK. Git hooks can remind but should not start the review.",
    policy: RepositoryOnly,
    sources: [],
    source_check: None,
};
