//! Ruff ANN001 for engineering scripts.

pub(super) const RULE: super::Rule = rule! {
    number: 34,
    code: "RUFF_SCRIPT_ANN001",
    title: "Ruff ANN001 for engineering scripts",
    requirements: "Enable Ruff ANN001 for the selected engineering script.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "@scripts",
        "src/funcs_for_ruff.rs",
        "src/funcs_for_script_probes.rs",
        "src/funcs_for_script_reuse.rs",
    ],
    source_check: None,
};
