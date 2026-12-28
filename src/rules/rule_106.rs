//! Repository policy for indirect recursive deletion.

pub(super) const RULE: super::Rule = rule! {
    number: 106,
    code: "RECURSIVE_DELETION_POLICY",
    title: "Recursive deletion policy for agents",
    requirements: "Document in the applicable AGENTS.md that agents must not delete directory trees directly or indirectly, including traversal, subprocesses and third-party helpers. Preserve and report unexpected contents. Delegate cleanup to the independent owner of the isolated run environment. Confirm with exempt 106 --repository --reason. This cannot waive rule 99.",
    policy: RepositoryOnly,
    sources: [
        "@reminders",
    ],
    source_check: None,
};
