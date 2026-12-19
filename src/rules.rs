use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ExemptionPolicy {
    RepositoryOnly,
    FileOnly,
    Unavailable,
    SourceScoped,
}

impl ExemptionPolicy {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::RepositoryOnly => "repository_only",
            Self::FileOnly => "file_only",
            Self::Unavailable => "unavailable",
            Self::SourceScoped => "source_scoped",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    content = "path",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub(crate) enum ExemptionScope {
    Repository,
    Directory(PathBuf),
    File(PathBuf),
}

impl ExemptionScope {
    pub(crate) fn parts(&self) -> (&'static str, &Path) {
        match self {
            Self::Repository => ("repository", Path::new("")),
            Self::Directory(path) => ("directory", path),
            Self::File(path) => ("file", path),
        }
    }

    pub(crate) fn validate(&self, policy: ExemptionPolicy) -> bool {
        match policy {
            ExemptionPolicy::Unavailable => false,
            ExemptionPolicy::RepositoryOnly => matches!(self, Self::Repository),
            ExemptionPolicy::FileOnly => matches!(self, Self::File(path) if is_repo_path(path)),
            ExemptionPolicy::SourceScoped => {
                matches!(self, Self::Repository) || is_repo_path(self.parts().1)
            }
        }
    }

    pub(crate) fn rank(&self, path: &Path) -> Option<(u8, usize)> {
        match self {
            Self::Repository => Some((0, 0)),
            Self::Directory(directory) if path.starts_with(directory) && path != directory => {
                Some((1, directory.components().count()))
            }
            Self::File(file) if path == file => Some((2, 0)),
            _ => None,
        }
    }
}

pub(crate) fn is_repo_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path.to_str().is_some()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        && path.as_os_str() == path.components().collect::<PathBuf>().as_os_str()
}

#[derive(Serialize)]
pub(crate) struct Rule {
    pub(crate) number: u16,
    #[serde(skip)]
    pub(crate) code: &'static str,
    pub(crate) title: &'static str,
    pub(crate) requirements: &'static str,
    pub(crate) policy: ExemptionPolicy,
    #[serde(skip)]
    detector: &'static [&'static str],
}

impl Rule {
    pub(crate) fn fingerprint(&self, scope: &ExemptionScope) -> String {
        let (kind, path) = scope.parts();
        fingerprint(
            [
                self.title,
                self.requirements,
                self.policy.label(),
                kind,
                path.to_str().unwrap_or(""),
            ]
            .into_iter()
            .chain(self.detector.iter().copied()),
        )
    }
}

fn fingerprint<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

pub(crate) fn by_number(number: u16) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.number == number)
}

pub(crate) fn by_code(code: &str) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.code == code)
}

const DATABASE_TEST_DETECTOR: &[&str] = &[
    include_str!("rust/funcs_for_database_tests.rs"),
    include_str!("rust/funcs_for_database_tests/test_modules.rs"),
    include_str!("rust/funcs_for_cargo_metadata.rs"),
];

const SQLX_DETECTOR: &[&str] = &[
    include_str!("rust/funcs_for_sqlx_queries.rs"),
    include_str!("general/type_line_reasons.rs"),
    include_str!("general/funcs_for_source_reasons.rs"),
    include_str!("rust/funcs_for_source_reasons.rs"),
];

const SQL_DETECTOR: &[&str] = &[
    include_str!("general/type_line_reasons.rs"),
    include_str!("database.rs"),
    include_str!("database/columns.rs"),
    include_str!("database/document.rs"),
    include_str!("general/type_intent_boundaries.rs"),
    include_str!("database/queries.rs"),
    include_str!("rust/funcs_for_sqlx_queries.rs"),
    include_str!("general/funcs_for_source_reasons.rs"),
];

const THIN_WRAPPER_DETECTOR: &[&str] = &[
    include_str!("rust/funcs_for_thin_wrappers.rs"),
    include_str!("rust/funcs_for_source_reasons.rs"),
    include_str!("general/type_line_reasons.rs"),
    include_str!("general/funcs_for_source_reasons.rs"),
];

pub(crate) const RULES: &[Rule] = &[
    Rule {
        number: 1,
        code: "REVIEWER_REQUIREMENTS",
        title: "Reviewer requirements need an explicit repository decision.",
        requirements: "Record how the repository specifies review and re-review, reviewer configuration, session reuse, and read-only access.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 3,
        code: "COMMIT_REVIEW_REQUIREMENTS",
        title: "Review of the staged change needs an explicit repository decision.",
        requirements: "Before committing, have the AI request independent review of git diff --cached for one work unit. Commit only after PASS on the same staged change. Stop and report BLOCK. Git hooks can remind but should not start the review.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 4,
        code: "COMMIT_MESSAGE_REQUIREMENTS",
        title: "Commit message checking needs an explicit repository decision.",
        requirements: "Configure the project's commit-msg hook to check that Abstraction:, Algorithm:, Organization:, and Invariant: each occur once in order with non-empty content.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 5,
        code: "RUST_STRING_MATCH",
        title: "Rust string match",
        requirements: "Review distinct unguarded string literals in one Rust match above the configured threshold.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("rust/funcs_for_string_matches.rs"),
            include_str!("funcs_for_source_checks_cli.rs"),
        ],
    },
    Rule {
        number: 6,
        code: "NESTING_DEPTH",
        title: "Control flow nesting",
        requirements: "Review Rust and Python control flow above the configured nesting depth.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("general/funcs_for_nesting.rs"),
            include_str!("rust/funcs_for_nesting.rs"),
            include_str!("python/funcs_for_nesting.rs"),
            include_str!("funcs_for_nesting_cli.rs"),
            include_str!("funcs_for_check_cli.rs"),
        ],
    },
    Rule {
        number: 7,
        code: "PYTHON_STRING_MATCH",
        title: "Python string match",
        requirements: "Review distinct unguarded string literals in one Python match above the configured threshold.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("python/funcs_for_string_matches.rs"),
            include_str!("funcs_for_source_checks_cli.rs"),
        ],
    },
    Rule {
        number: 8,
        code: "RUST_RESULT_TUPLE",
        title: "Rust tuple result",
        requirements: "Review explicitly declared multi-element Rust tuple return values and Result success payloads.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_named_results.rs")],
    },
    Rule {
        number: 9,
        code: "PYTHON_RESULT_TUPLE",
        title: "Python tuple result",
        requirements: "Review explicit fixed multi-element tuple return annotations in Python module functions and direct methods.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("python/funcs_for_named_results.rs")],
    },
    Rule {
        number: 10,
        code: "RUST_ANY_TYPE",
        title: "Rust Any type",
        requirements: "Verify Clippy reports the standard Any trait in the project policy probe.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("../scripts/check_native_policy.py")],
    },
    Rule {
        number: 11,
        code: "PYTHON_ANY_TYPE",
        title: "Python Any type",
        requirements: "Verify Ruff ANN401 reports explicit Any in the project policy probe and review Ruff findings.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("../scripts/check_native_policy.py"),
            include_str!("funcs_for_python_types_cli.rs"),
            include_str!("funcs_for_ruff.rs"),
        ],
    },
    Rule {
        number: 12,
        code: "RUST_TYPE_OWNER",
        title: "Rust owner declaration",
        requirements: "Require a corresponding visible PascalCase type in an explicitly named type owner file.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_layout.rs")],
    },
    Rule {
        number: 13,
        code: "RUST_TEST_MODULE",
        title: "Rust test module",
        requirements: "Report visible inline unit test modules in an owner source.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_layout.rs")],
    },
    Rule {
        number: 14,
        code: "RUST_IMPL_MODULE",
        title: "Rust implementation module",
        requirements: "Report visible inline impls_for modules in an owner source.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_layout.rs")],
    },
    Rule {
        number: 15,
        code: "RUST_DOMAIN_WRAPPER",
        title: "Rust domain wrapper",
        requirements: "Review directly declared domain wrappers in a selected single-domain crate entry.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("rust/funcs_for_crate_layout.rs"),
            include_str!("funcs_for_single_domain_cli.rs"),
        ],
    },
    Rule {
        number: 16,
        code: "SQLX_STATIC_RUNTIME_QUERY",
        title: "Static SQL in runtime SQLx calls",
        requirements: boring_linter::rust::STATIC_QUERY_REQUIREMENT,
        policy: ExemptionPolicy::SourceScoped,
        detector: SQLX_DETECTOR,
    },
    Rule {
        number: 17,
        code: "RUST_INTENT_COMMENT",
        title: "Rust intent comment",
        requirements: "Review configured AST-anchored intent comment boundaries in Rust.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("rust/funcs_for_intent_comments.rs"),
            include_str!("general/type_intent_boundaries.rs"),
            include_str!("funcs_for_intent_comments_cli.rs"),
        ],
    },
    Rule {
        number: 18,
        code: "PYTHON_INTENT_COMMENT",
        title: "Python intent comment",
        requirements: "Review configured AST-anchored intent comment boundaries in Python.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("python/funcs_for_intent_comments.rs"),
            include_str!("general/type_intent_boundaries.rs"),
            include_str!("funcs_for_intent_comments_cli.rs"),
        ],
    },
    Rule {
        number: 19,
        code: "PYTHON_SCRIPT_ANNOTATIONS",
        title: "Python script annotations",
        requirements: "Report missing script annotations under Ruff ANN001, ANN002, ANN003, ANN201, ANN202, ANN204, ANN205 and ANN206.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("funcs_for_python_scripts_cli.rs"),
            include_str!("funcs_for_ruff.rs"),
        ],
    },
    Rule {
        number: 20,
        code: "PYTHON_SCRIPT_SUBPROCESS_CHECK",
        title: "Python subprocess check argument",
        requirements: "Report subprocess.run calls missing an explicit check argument under Ruff PLW1510.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("funcs_for_python_scripts_cli.rs"),
            include_str!("funcs_for_ruff.rs"),
        ],
    },
    Rule {
        number: 21,
        code: "PYTHON_SCRIPT_RESOURCE_CONTEXT",
        title: "Python file context",
        requirements: "Report file calls lacking a context manager under Ruff SIM115.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("funcs_for_python_scripts_cli.rs"),
            include_str!("funcs_for_ruff.rs"),
        ],
    },
    Rule {
        number: 22,
        code: "RUST_MAGIC_LITERAL",
        title: "Rust magic literal candidate",
        requirements: "Review direct numeric, character and string literals in Rust syntax outside named constants and enum discriminants.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("rust/funcs_for_literals.rs"),
            include_str!("general/funcs_for_literals.rs"),
        ],
    },
    Rule {
        number: 23,
        code: "PYTHON_MAGIC_LITERAL",
        title: "Python magic literal candidate",
        requirements: "Review direct numeric and string literals in Python syntax outside named constants, recognizable enum members, annotations and documentation strings.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("python/funcs_for_literals.rs"),
            include_str!("general/funcs_for_literals.rs"),
        ],
    },
    Rule {
        number: 24,
        code: "MATERIALIZATION_REVIEW",
        title: "Container materialization",
        requirements: "Use lazy iteration by default. For recognizable materialization, explain why the complete collection or reusable buffer is necessary, how it is used, and what limits memory growth.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("general/funcs_for_source_reasons.rs"),
            include_str!("rust/funcs_for_source_reasons.rs"),
            include_str!("python/funcs_for_source_reasons.rs"),
        ],
    },
    Rule {
        number: 25,
        code: "LOOP_BRANCH_REVIEW",
        title: "Branch inside loop",
        requirements: "Explain why a branch inside a loop needs per-iteration evaluation.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("general/funcs_for_source_reasons.rs"),
            include_str!("rust/funcs_for_source_reasons.rs"),
            include_str!("python/funcs_for_source_reasons.rs"),
        ],
    },
    Rule {
        number: 26,
        code: "ANONYMOUS_TUPLE",
        title: "Anonymous tuple",
        requirements: "Use named types instead of anonymous tuple values, types and destructuring unless an external contract requires a tuple.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("general/funcs_for_source_reasons.rs"),
            include_str!("rust/funcs_for_source_reasons.rs"),
            include_str!("python/funcs_for_source_reasons.rs"),
        ],
    },
    Rule {
        number: 27,
        code: boring_linter::rust::OWNER_MODULE_DIAGNOSTIC,
        title: "Rust module ownership",
        requirements: "Check named type, implementation, function, test and test-support modules against their declared Rust owners.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("rust/funcs_for_owner_modules.rs"),
            include_str!("rust/funcs_for_analyzer.rs"),
        ],
    },
    Rule {
        number: 28,
        code: "PYTHON_PROPERTY_TEST_REVIEW",
        title: "Python property test review",
        requirements: "Decide which invariants need property tests and use Hypothesis where needed. Record the decision with exempt 28 --repository --reason.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 29,
        code: "PYTEST_RUN",
        title: "Pytest execution",
        requirements: "Run the project's Python test suite with python3 -m pytest.",
        policy: ExemptionPolicy::Unavailable,
        detector: &[include_str!("funcs_for_check_cli.rs")],
    },
    Rule {
        number: crate::funcs_for_script_ratio::SCRIPT_RATIO_NUMBER,
        code: crate::funcs_for_script_ratio::SCRIPT_RATIO,
        title: "Shell share of tracked scripts",
        requirements: "Keep Shell within the configured share of tracked Shell and Python code lines.",
        policy: ExemptionPolicy::Unavailable,
        detector: &[
            include_str!("funcs_for_script_ratio.rs"),
            include_str!("funcs_for_script_reuse.rs"),
        ],
    },
    Rule {
        number: 31,
        code: "PYTHON_SCRIPT_VARIABLE_ANNOTATION",
        title: "Python variable annotation",
        requirements: "Annotate new variables in simple assignments in engineering scripts.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("python/funcs_for_variable_annotations.rs")],
    },
    Rule {
        number: 32,
        code: "SCRIPT_CALL_NOT_FOUND_IN_PRE_COMMIT",
        title: "Script invocation in pre-commit",
        requirements: "Review the call sites and record an exemption when CI-only execution is intentional.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_reuse.rs")],
    },
    Rule {
        number: 33,
        code: "SCRIPT_CALL_NOT_FOUND_IN_CI",
        title: "Script invocation in CI",
        requirements: "Review the call sites and record an exemption when pre-commit-only execution is intentional.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_reuse.rs")],
    },
    Rule {
        number: 34,
        code: "RUFF_SCRIPT_ANN001",
        title: "Ruff ANN001 for engineering scripts",
        requirements: "Enable Ruff ANN001 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 35,
        code: "RUFF_SCRIPT_ANN002",
        title: "Ruff ANN002 for engineering scripts",
        requirements: "Enable Ruff ANN002 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 36,
        code: "RUFF_SCRIPT_ANN003",
        title: "Ruff ANN003 for engineering scripts",
        requirements: "Enable Ruff ANN003 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 37,
        code: "RUFF_SCRIPT_ANN201",
        title: "Ruff ANN201 for engineering scripts",
        requirements: "Enable Ruff ANN201 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 38,
        code: "RUFF_SCRIPT_ANN202",
        title: "Ruff ANN202 for engineering scripts",
        requirements: "Enable Ruff ANN202 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 39,
        code: "RUFF_SCRIPT_ANN204",
        title: "Ruff ANN204 for engineering scripts",
        requirements: "Enable Ruff ANN204 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 40,
        code: "RUFF_SCRIPT_ANN205",
        title: "Ruff ANN205 for engineering scripts",
        requirements: "Enable Ruff ANN205 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 41,
        code: "RUFF_SCRIPT_ANN206",
        title: "Ruff ANN206 for engineering scripts",
        requirements: "Enable Ruff ANN206 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 42,
        code: "RUFF_SCRIPT_ANN401",
        title: "Ruff ANN401 for engineering scripts",
        requirements: "Enable Ruff ANN401 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 43,
        code: "RUFF_SCRIPT_SIM115",
        title: "Ruff SIM115 for engineering scripts",
        requirements: "Enable Ruff SIM115 for the selected engineering script.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("funcs_for_script_probes.rs")],
    },
    Rule {
        number: 44,
        code: "RUST_TEST_PLACEMENT_REVIEW",
        title: "Rust test placement convention",
        requirements: "Document in the applicable AGENTS.md that public API acceptance and end-to-end tests go in the crate-root tests/ directory and implementation-specific unit tests go in nearby tests_for_ modules. Record the decision with exempt 44 --repository --reason.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 45,
        code: "RUST_WORKSPACE_ROLE_PREFIX",
        title: "Rust workspace crate prefix",
        requirements: "For workspace packages under crates/<group>/, require a package name starting with <group>- followed by a name.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_workspace_roles.rs")],
    },
    Rule {
        number: 46,
        code: "RUST_SHARED_CONST_LOCATION",
        title: "Rust shared constant location",
        requirements: "Place constants used by at least two modules in the entry-level consts.rs.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_shared_items.rs")],
    },
    Rule {
        number: 47,
        code: "RUST_SHARED_ERROR_LOCATION",
        title: "Rust shared error location",
        requirements: "Place error types used by at least two modules in the entry-level errors.rs.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_shared_items.rs")],
    },
    Rule {
        number: 48,
        code: "RUST_SHARED_ERROR_THISERROR",
        title: "Rust shared error derives",
        requirements: "Define shared error types with thiserror::Error.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[include_str!("rust/funcs_for_shared_items.rs")],
    },
    Rule {
        number: 49,
        code: "RUST_PROPERTY_TEST_REVIEW",
        title: "Rust property test review",
        requirements: "Document in the applicable AGENTS.md when Rust property tests use proptest. Prioritize boundary values, unusual inputs, and generated samples. Record the project decision with exempt 49 --repository --reason.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 50,
        code: "RUST_BORROW_PARAMETER",
        title: "Rust borrowed parameters",
        requirements: "Prefer references for Rust parameters unless their types implement Copy. Review by-value candidates and record a reason with boring:reason[50] when appropriate.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("rust/funcs_for_source_reasons.rs"),
            include_str!("general/funcs_for_source_reasons.rs"),
        ],
    },
    Rule {
        number: 51,
        code: "RUST_MUTABLE_SCOPE",
        title: "Rust mutable binding scope",
        requirements: "Keep mutable local bindings in the smallest possible block. Use boring:reason[51] at its closing brace or on the preceding line to explain which operations require this scope and when it could be narrowed.",
        policy: ExemptionPolicy::SourceScoped,
        detector: &[
            include_str!("rust/funcs_for_mutable_scopes.rs"),
            include_str!("general/funcs_for_source_reasons.rs"),
        ],
    },
    Rule {
        number: 52,
        code: "RUST_STREAMING_POLICY_REVIEW",
        title: "Rust streaming and memory reuse convention",
        requirements: "Document in the applicable AGENTS.md that lazy iteration is the default, memory reuse and valid lifetimes take precedence over functional style, and each materialization requires an explicit explanation of necessity and memory growth. Aim for O(1) extra space where possible. Review materialization and copying beyond the syntactic checks. Record the project decision with exempt 52 --repository --reason.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 53,
        code: "SQL_TABLE_DOCUMENT",
        title: "Missing or inconsistent table declaration",
        requirements: "At the SQL file head use -- boring:table {\"name\":\"t\",\"purpose\":\"...\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}. Classify every column once.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 54,
        code: "SQL_COLUMN_EXPANSION",
        title: "Nullable or added column",
        requirements: "Consider a separate relation for an independent fact. Explain why this column belongs here. Use boring:reason[54] above the reported line.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 55,
        code: "SQL_PRIMARY_KEY",
        title: "Table without an explicit primary key",
        requirements: "Declare a primary key or explain how this relation is identified. Use boring:reason[55] above the reported line.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 56,
        code: "SQL_FOREIGN_KEY",
        title: "Declared reference without an explicit foreign key",
        requirements: "Declare REFERENCES or a foreign key, or explain why this identifier is independent or constrained elsewhere. Use boring:reason[56] above the reported line.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 57,
        code: "SQL_REPEATED_DERIVATION",
        title: "Repeated SQL expression",
        requirements: "Consider a shared view for repeated derivations or explain why they should evolve separately. Use boring:reason[57] above the reported line.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 58,
        code: "SQL_ATOMIC_OPERATION",
        title: "Transaction, locking read or read before write",
        requirements: "Prefer a conditional write when sufficient. Explain the operations or invariant requiring coordination. Use boring:reason[58] above the reported line.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 59,
        code: "SQL_MATERIALIZATION",
        title: "Stored derivation",
        requirements: "Prefer a view. Use -- boring:materialization JSON at the SQL file head with name and final, or name, why, maintain, invalidate and rebuild. Use boring:reason[59] for a local exception.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 60,
        code: "SQL_PARSE_REVIEW",
        title: "SQL coverage gap",
        requirements: "Check this statement with the target database. Explain unsupported syntax or correct the SQL. Use boring:reason[60] above the reported line.",
        policy: ExemptionPolicy::SourceScoped,
        detector: SQL_DETECTOR,
    },
    Rule {
        number: 61,
        code: "DATABASE_OPERATION_TEST",
        title: "Database operation tests",
        requirements: "Mirror each query or mutation in tests/databases/<kind>/<relations>/tests_for_<operation>.rs. Connect it to a Cargo test target and declare a test. Only uncertain test wiring permits a file exemption.",
        policy: ExemptionPolicy::FileOnly,
        detector: DATABASE_TEST_DETECTOR,
    },
    Rule {
        number: 62,
        code: "DATABASE_MIGRATION_TEST",
        title: "Individual migration tests",
        requirements: "Provide a dedicated tests/migrations/tests_for_<version>_<name>.rs for each migration. Connect it to a Cargo test target and test its effect on existing data. Only uncertain test wiring permits a file exemption.",
        policy: ExemptionPolicy::FileOnly,
        detector: DATABASE_TEST_DETECTOR,
    },
    Rule {
        number: 63,
        code: "DATABASE_MIGRATION_SUITE",
        title: "Full migration tests",
        requirements: "Connect tests/migrations/tests_for_all_migrations.rs to a Cargo test target. Test rebuilding, upgrading and rerunning migrations on an isolated database. Only uncertain test wiring permits a file exemption.",
        policy: ExemptionPolicy::FileOnly,
        detector: DATABASE_TEST_DETECTOR,
    },
    Rule {
        number: 64,
        code: boring_linter::rust::MODULE_PATH_RULE,
        title: "Rust module path overrides",
        requirements: boring_linter::rust::MODULE_PATH_REQUIREMENT,
        policy: ExemptionPolicy::Unavailable,
        detector: &[include_str!("rust/funcs_for_module_paths.rs")],
    },
    Rule {
        number: 65,
        code: "SQLX_UNCHECKED_QUERY",
        title: "SQLx unchecked macros",
        requirements: boring_linter::rust::UNCHECKED_QUERY_REQUIREMENT,
        policy: ExemptionPolicy::SourceScoped,
        detector: SQLX_DETECTOR,
    },
    Rule {
        number: 66,
        code: "SQLX_RUNTIME_QUERY",
        title: "SQLx runtime SQL and query builders",
        requirements: boring_linter::rust::RUNTIME_QUERY_REQUIREMENT,
        policy: ExemptionPolicy::SourceScoped,
        detector: SQLX_DETECTOR,
    },
    Rule {
        number: 67,
        code: "DATABASE_TEST_ISOLATION",
        title: "Database tests belong to development and CI.",
        requirements: "Development or CI must provision the test database, run tests and clean up on success or failure. Keep test data and credentials separate from development and production. Deploy may gate on results but must not run tests or manage their database. Record how the project enforces this with exempt 67 --repository --reason.",
        policy: ExemptionPolicy::RepositoryOnly,
        detector: &[],
    },
    Rule {
        number: 68,
        code: "RUST_FORWARDING_FUNCTION",
        title: "Rust forwarding functions",
        requirements: boring_linter::rust::FORWARDING_REQUIREMENT,
        policy: ExemptionPolicy::SourceScoped,
        detector: THIN_WRAPPER_DETECTOR,
    },
    Rule {
        number: 69,
        code: "RUST_SINGLE_FIELD_STRUCT",
        title: "Rust single-field structures",
        requirements: boring_linter::rust::WRAPPER_REQUIREMENT,
        policy: ExemptionPolicy::SourceScoped,
        detector: THIN_WRAPPER_DETECTOR,
    },
];

// Frozen conversion from published alias-based lock formats.
pub(crate) const LEGACY: &[(&str, &str, u16, &str)] = &[
    (
        "REVIEWER_REQUIREMENTS",
        "117c943521a5b69090b66031da14469497b2032377bb0b4a65f068f31dd544d5",
        1,
        "ac2123a752c68cf7f2f5bffe75a350f0dd3345c6adaab66072da1f832df8a602",
    ),
    (
        "COMMIT_REVIEW_REQUIREMENTS",
        "cc9d9d395c42e5a8a1cc10bb17a8e26720a751d915161edd2b3a5e5279396f03",
        3,
        "4aa095e65ecb6280b817896c27142582f46ba8e525db565023e823df1581040d",
    ),
    (
        "COMMIT_MESSAGE_REQUIREMENTS",
        "a949e2df4f46caceb39aa53d3ccb4778f68b8e72020d128e26274df1bcedc5bb",
        4,
        "26d3f6676a06af8549decdd05cbf7ce61710c6503739c09819558e2de7402252",
    ),
];
