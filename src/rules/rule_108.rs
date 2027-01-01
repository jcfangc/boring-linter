//! One project script invocation per declaration task.

pub(super) const RULE: super::Rule = rule! {
    number: 108,
    code: "MULTIPLE_SCRIPT_CALLS",
    title: "Multiple project script calls in one hook or workflow job",
    requirements: "Call one project entry point once per job or hook, e.g. python3 scripts/main.py ci. Move sequencing and resource management into a Python workflow that composes reusable functions. Keep environment setup in the platform.",
    policy: SourceScoped,
    sources: [
        "@scripts",
        "src/funcs_for_script_reuse.rs",
    ],
    source_check: None,
};
