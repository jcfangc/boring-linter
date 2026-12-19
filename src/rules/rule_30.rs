//! Shell share of tracked scripts.

pub(super) const RULE: super::Rule = rule! {
    number: 30,
    code: "SHELL_SCRIPT_RATIO",
    title: "Shell share of tracked scripts",
    requirements: "Keep Shell within the configured share of tracked Shell and Python code lines.",
    policy: Unavailable,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_script_ratio.rs",
        "src/funcs_for_script_reuse.rs",
    ],
    source_check: None,
};
