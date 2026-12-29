//! Regressions for defects found during review.

pub(super) const RULE: super::Rule = rule! {
    number: 107,
    code: "REVIEW_BLOCK_REGRESSION",
    title: "Regression coverage for each reviewer BLOCK",
    requirements: "Document in the applicable AGENTS.md how each reviewer BLOCK is covered. Retain a minimal regression or cite an existing test. Verify failure before the fix and success afterwards. When automation is infeasible, explain why and provide manual verification. On re-review, check the original defect and related variants. Confirm with exempt 107 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "@reminders",
    ],
    source_check: None,
};
