//! Script invocation in CI.

pub(super) const RULE: super::Rule = rule! {
    number: 33,
    code: "SCRIPT_CALL_NOT_FOUND_IN_CI",
    title: "Script invocation in CI",
    requirements: "Review the call sites and record an exemption when pre-commit-only execution is intentional.",
    policy: SourceScoped,
    sources: [
        "@scripts",
        "src/funcs_for_script_reuse.rs",
    ],
    source_check: None,
};
