//! Ruff ANN003 for engineering scripts.

pub(super) const RULE: super::Rule = rule! {
    number: 36,
    code: "RUFF_SCRIPT_ANN003",
    title: "Ruff ANN003 for engineering scripts",
    requirements: "Enable Ruff ANN003 for the selected engineering script.",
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
