//! Script invocation in pre-commit.

pub(super) const RULE: super::Rule = rule! {
    number: 32,
    code: "SCRIPT_CALL_NOT_FOUND_IN_PRE_COMMIT",
    title: "Script invocation in pre-commit",
    requirements: "Review the call sites and record an exemption when CI-only execution is intentional.",
    policy: SourceScoped,
    sources: [
        "@scripts",
        "src/funcs_for_script_reuse.rs",
    ],
    source_check: None,
};
