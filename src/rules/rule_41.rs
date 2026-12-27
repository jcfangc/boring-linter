//! Ruff ANN206 for engineering scripts.

pub(super) const RULE: super::Rule = rule! {
    number: 41,
    code: "RUFF_SCRIPT_ANN206",
    title: "Ruff ANN206 for engineering scripts",
    requirements: "Enable Ruff ANN206 for the selected engineering script.",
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
