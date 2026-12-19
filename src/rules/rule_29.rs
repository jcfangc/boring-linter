//! Pytest execution.

pub(super) const RULE: super::Rule = rule! {
    number: 29,
    code: "PYTEST_RUN",
    title: "Pytest execution",
    requirements: "Run the project's Python test suite with python3 -m pytest.",
    policy: Unavailable,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_pytest.rs",
    ],
    source_check: None,
};
