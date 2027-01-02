// boring:reason[110] One catalog baseline drives the dependency impact matrix and its lock compatibility assertions. Splitting would duplicate that baseline.
pub mod cli;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use cli::Fixture;
use serde_json::Value;

mod fingerprints {
    include!("../build_support/funcs_for_rule_fingerprints.rs");
}
include!("../build_support/rule_catalog.rs");

const SOURCE_EDIT: &[u8] = b"\n// Source change.\n";
const PRIOR_REVISION: &[u8] = b"// old revision";
const SINGLE_FIELD_RULE: u16 = 69;
const UNUSED_SELECTOR: u16 = 1000;
const ONE_READ: usize = 1;
const ROOT_VERSION_ONLY: usize = 1;
const ADAPTER_RS: &str = "adapter.rs";
const ANOTHER_NUMERIC_SELECTOR: &str = "ANOTHER_NUMERIC_SELECTOR";
const A_CHANGED_REQUIREMENT: &str = "A changed requirement.";
const BUILD_SUPPORT_RULE_CATALOG_RS: &str = "build_support/rule_catalog.rs";
const BUMPED_LOCK_PACKAGE: &str = "name = \"boring-linter\"\nversion = \"999.1.0\"";
const CASE_PREVIOUS_FINGERPRINT_NEEDS_RECONFIRMATION: &str =
    "previous-fingerprint-needs-reconfirmation";
const CASE_SHARED_CHANGE: &str = "shared-change";
const CASE_STALE_WITHOUT_SOURCE: &str = "stale-without-source";
const DIRECTORY: &str = "directory";
const EMPTY: &str = "";
const EMPTY_LOCK: &str = "[]";
const EXPANDED_SYN_FEATURES: &str = "features = [\"full\", \"visit\", \"visit-mut\"]";
const FILE: &str = "file";
const FILEONLY: &str = "FileOnly";
const MISSING_GROUP: &str = "@missing";
const OLD_JSON: &str = "old.json";
const ORIGINAL_SYN_FEATURES: &str = "features = [\"full\", \"visit\"]";
const PRESERVE_THE_PROTOCOL_DISPATCH_GATES: &str = "Preserve the protocol dispatch gates.";
const PREVIOUS_LOCK_JSON: &str = "previous-lock.json";
const PROTOCOL_DISPATCH: &str = "Protocol dispatch";
const REPOSITORY: &str = "repository";
const RULE_6: &str = "6";
const SRC_FUNCS_FOR_CHECK_CLI_RS: &str = "src/funcs_for_check_cli.rs";
const SRC_FUNCS_FOR_INIT_RS: &str = "src/funcs_for_init.rs";
const SRC_GENERAL_FUNCS_FOR_REASON_NUMBER_RS: &str = "src/general/funcs_for_reason_number.rs";
const SRC_GIT_WORKTREE_STAGED_RS: &str = "src/git_worktree/staged.rs";
const SRC_MAIN_RS: &str = "src/main.rs";
const SRC_RULES_RS: &str = "src/rules.rs";
const SRC_RUST_RS: &str = "src/rust.rs";
const VERSION_999_1_0: &str = "version = \"999.1.0\"";

fn source(path: &str) -> io::Result<Vec<u8>> {
    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
}

fn baseline() -> BTreeMap<u16, String> {
    fingerprints::compute(catalog::RULES, source).unwrap()
}

fn changed(before: &BTreeMap<u16, String>, after: &BTreeMap<u16, String>) -> Vec<u16> {
    // boring:reason[24] Keep the changed rule numbers in catalog order for exact diff assertions and repeated membership checks.
    before
        .keys()
        .copied()
        .filter(|number| before[number] != after[number])
        .collect()
}

// Use the actual production catalog and copies of dependency bytes. No
// mutations of the checkout or rebuilds inside the test process are necessary.
fn change_file(path: &str) -> BTreeMap<u16, String> {
    fingerprints::compute(catalog::RULES, |name| {
        // Read a fresh copy so the checkout remains unchanged across trials.
        let mut bytes = source(name)?;
        // Perturb just the dependency under test.
        if name == path {
            // Append bytes so even a comment-only source change exercises invalidation.
            bytes.extend_from_slice(SOURCE_EDIT);
        }
        Ok(bytes)
    }) // boring:reason[51] The callback retains the byte buffer until the selected edit is complete and then transfers it to the hasher.
    .unwrap()
}

// Model the set of rules that should observe one dependency change.
struct Impact {
    file: &'static str,
    consumers: &'static [u16],
}
const EXCLUSIVE_INPUTS: &[Impact] = &[
    Impact {
        file: "src/rust/funcs_for_forwarding.rs",
        consumers: &[68],
    },
    Impact {
        file: "src/rust/funcs_for_single_field_structs.rs",
        consumers: &[69],
    },
    Impact {
        file: "src/funcs_for_nesting_cli.rs",
        consumers: &[6],
    },
    Impact {
        file: "src/database/query_materialization.rs",
        consumers: &[86],
    },
    Impact {
        file: "src/database/implicit_actions.rs",
        consumers: &[87],
    },
    Impact {
        file: "src/database/lock_scope.rs",
        consumers: &[90],
    },
    Impact {
        file: "src/rust/funcs_for_database_tests/concurrency.rs",
        consumers: &[92],
    },
    Impact {
        file: "src/rust/funcs_for_database_tests/isolation.rs",
        consumers: &[96],
    },
    Impact {
        file: "templates/cargo_runner.py",
        consumers: &[97],
    },
    Impact {
        file: "templates/cargo_config.toml",
        consumers: &[97],
    },
    Impact {
        file: "src/runner_check.rs",
        consumers: &[97],
    },
];
const TRANSITIVE_INPUTS: &[Impact] = &[
    Impact {
        file: "src/rust/funcs_for_line_comments.rs",
        consumers: &[27, 51, 78, 81],
    },
    Impact {
        file: "src/rust/funcs_for_owner_modules/funcs_for_theme_header.rs",
        consumers: &[27],
    },
    Impact {
        file: "src/general/type_line_reasons.rs",
        consumers: &[24, 25, 26, 50, 68, 69, 94, 95],
    },
    Impact {
        file: "src/rust/funcs_for_cargo_metadata.rs",
        consumers: &[15, 27, 45, 61],
    },
    Impact {
        file: "src/funcs_for_script_reuse.rs",
        consumers: &[31, 32, 33, 34, 43, 108],
    },
    Impact {
        file: "src/funcs_for_ruff.rs",
        consumers: &[11, 19, 20, 21, 34, 43],
    },
    Impact {
        file: "src/rust/funcs_for_cargo_project.rs",
        consumers: &[44, 45, 49, 52],
    },
    Impact {
        file: "src/funcs_for_source_scan.rs",
        consumers: &[6, 67, 68, 69, 109, 110],
    },
    Impact {
        file: "src/database/actions.rs",
        consumers: &[82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93],
    },
    Impact {
        file: "src/database/upsert.rs",
        consumers: &[82, 93],
    },
    Impact {
        file: "src/database/update_evidence.rs",
        consumers: &[88, 89, 91, 92],
    },
    Impact {
        file: "src/database/shared_writes.rs",
        consumers: &[91, 92],
    },
    Impact {
        file: "src/rust/funcs_for_function_tests.rs",
        consumers: &[94, 95],
    },
    Impact {
        file: "src/rust/funcs_for_function_tests/properties.rs",
        consumers: &[95],
    },
    Impact {
        file: "src/rust/funcs_for_database_tests/test_modules.rs",
        consumers: &[61, 62, 63, 92, 94, 95, 96],
    },
    Impact {
        file: "src/database/write_clauses.rs",
        consumers: &[83, 84, 85],
    },
    Impact {
        file: "src/database/operation_path.rs",
        consumers: &[70, 71, 73, 75, 84, 91, 92],
    },
    Impact {
        file: "src/rust.rs",
        consumers: &[5, 6, 15, 68, 69, 110],
    },
    Impact {
        file: "src/python.rs",
        consumers: &[6, 7, 23, 31, 109, 110],
    },
];

#[test]
fn independent_rules_share_only_their_declared_dependencies() {
    let before = baseline();
    // A dedicated input must revoke exactly one rule.
    for &Impact { file, consumers } in EXCLUSIVE_INPUTS {
        // An unrelated revocation is as much a regression as a missed one.
        assert_eq!(changed(&before, &change_file(file)), consumers, "{file}");
    }
    let shared = changed(
        &before,
        &change_file(SRC_GENERAL_FUNCS_FOR_REASON_NUMBER_RS),
    );
    assert!(shared.contains(&68) && shared.contains(&69));
    assert!(!shared.contains(&6));
    // Registration alone is not a semantic dependency.
    assert_eq!(before, change_file("src/rules/catalog.rs"));
}

#[test]
fn filter_changes_invalidate_only_write_filter_and_lock_scope() {
    const FILTER: &str = "src/database/funcs_for_row_filter.rs";
    assert_eq!(changed(&baseline(), &change_file(FILTER)), [83, 90]);
}

#[test]
fn transitive_inputs_and_shared_exports_revoke_their_consumers() {
    let before = baseline();
    // Shared inputs must reach every listed consumer, including indirect users.
    for &Impact { file, consumers } in TRANSITIVE_INPUTS {
        // Calculate each impact against the original catalog to avoid cumulative drift.
        let affected = changed(&before, &change_file(file));
        assert!(
            consumers.iter().all(|n| affected.contains(n)),
            "{file}: {affected:?}"
        );
    }
}

#[test]
fn adding_or_renumbering_a_rule_preserves_other_fingerprints() {
    let before = baseline();
    let rule = Rule {
        number: UNUSED_SELECTOR,
        code: ANOTHER_NUMERIC_SELECTOR,
        ..*catalog::RULES
            .iter()
            .find(|r| r.number == SINGLE_FIELD_RULE)
            .unwrap()
    };
    // boring:reason[24] The fingerprint builder takes a contiguous catalog slice including the extra selector.
    let added: Vec<_> = catalog::RULES
        .iter()
        .copied()
        .chain(std::iter::once(rule))
        .collect();
    let after = fingerprints::compute(&added, source).unwrap();
    assert!(changed(&before, &after).is_empty());
    assert_eq!(after[&rule.number], before[&SINGLE_FIELD_RULE]);
}

#[test]
fn literal_policy_and_default_parameters_are_bound_to_the_rule() {
    let before = baseline();
    let index = catalog::RULES
        .iter()
        .position(|r| r.number == cli::NESTING_NUMBER)
        .unwrap();
    let original = catalog::RULES[index];
    // Vary one semantic input at a time while keeping the numeric selector fixed.
    for altered in [
        Rule {
            requirements: A_CHANGED_REQUIREMENT,
            ..original
        },
        Rule {
            policy: FILEONLY,
            ..original
        },
        Rule {
            source_check: original.source_check.map(|check| SourceSpec {
                by_default: true,
                ..check
            }),
            ..original
        },
    ] {
        // Keep the input catalog immutable across trials.
        let definitions = {
            // boring:reason[24] Copy the small static catalog to replace one entry without modifying other trials.
            let mut trial = catalog::RULES.to_vec();
            trial[index] = altered;
            trial
        }; // boring:reason[51] Only the indexed replacement needs mutable access.
        let after = fingerprints::compute(&definitions, source).unwrap();
        assert_eq!(changed(&before, &after), [6]);
    }
}

#[test]
fn build_reads_each_dependency_only_once_and_requires_all_of_them() {
    {
        // boring:reason[24] Count reads by input path across all consumers to detect duplicate I/O in a single catalog build.
        let mut reads = BTreeMap::<String, usize>::new();
        let result = fingerprints::compute(catalog::RULES, |path| {
            // Count at the reader boundary so a cache hit does not register as another read.
            *reads.entry(path.to_owned()).or_default() += ONE_READ;
            source(path)
        })
        .unwrap();
        assert_eq!(result, baseline());
        assert!(reads.values().all(|&count| count == 1));
    } // boring:reason[51] Per-path counters are needed only through the last read-count assertion.
    assert!(
        fingerprints::compute(catalog::RULES, |path| {
            if path == "src/rust/funcs_for_forwarding.rs" {
                return Err(io::Error::other("missing detector"));
            }
            source(path)
        })
        .is_err()
    );
}

#[test]
fn package_version_only_does_not_revoke_exemptions_but_dependency_changes_do() {
    let before = baseline();
    let after = fingerprints::compute(catalog::RULES, |path| {
        // Simulate a release bump without editing either Cargo file on disk.
        let bytes = source(path)?;
        // Only Cargo package metadata should change during the simulated release.
        if !matches!(path, "Cargo.toml" | "Cargo.lock") {
            // Preserve every other fingerprint input byte for byte.
            return Ok(bytes);
        }
        // The manifest and lockfile identify the root package differently.
        if path == cli::MANIFEST {
            // Replace only the project version, leaving dependency requirements untouched.
            let version = env!("CARGO_PKG_VERSION");
            let original = String::from_utf8(bytes).unwrap();
            return Ok(original
                .replacen(
                    &format!("version = \"{version}\""),
                    VERSION_999_1_0,
                    ROOT_VERSION_ONLY,
                )
                .into_bytes());
        }
        let version = env!("CARGO_PKG_VERSION");
        let original = String::from_utf8(bytes).unwrap();
        let start = format!("name = \"boring-linter\"\nversion = \"{version}\"");
        assert!(original.contains(&start));
        Ok(original.replace(&start, BUMPED_LOCK_PACKAGE).into_bytes())
    })
    .unwrap();
    assert_eq!(before, after);
    let dependency = fingerprints::compute(catalog::RULES, |path| {
        // Start a separate trial from the unmodified checkout.
        let bytes = source(path)?;
        // Isolate a feature change to the manifest alone.
        if path != cli::MANIFEST {
            // Keep dependency source and locked versions fixed for this comparison.
            return Ok(bytes);
        }
        let original = String::from_utf8(bytes).unwrap();
        assert!(original.contains("features = [\"full\", \"visit\"]"));
        Ok(original
            .replace(ORIGINAL_SYN_FEATURES, EXPANDED_SYN_FEATURES)
            .into_bytes())
    })
    .unwrap();
    assert_eq!(changed(&before, &dependency).len(), before.len());
}

// Compare the CLI representation of each scope with its digest inputs.
struct ScopeDigest {
    args: &'static [&'static str],
    kind: &'static str,
    path: &'static str,
}
const POLICY_KEY: &str = "policy";
const SOURCE_POLICY: &str = "source_scoped";
const REPO_POLICY: &str = "repository_only";
const SCOPES: [ScopeDigest; 3] = [
    ScopeDigest {
        args: &[cli::REPOSITORY_FLAG],
        kind: REPOSITORY,
        path: EMPTY,
    },
    ScopeDigest {
        args: &[cli::DIRECTORY_FLAG, cli::SOURCE_DIR],
        kind: DIRECTORY,
        path: cli::SOURCE_DIR,
    },
    ScopeDigest {
        args: &[cli::FILE_FLAG, cli::LIBRARY_ROOT],
        kind: FILE,
        path: cli::LIBRARY_ROOT,
    },
];

#[test]
fn compiled_catalog_and_runtime_scope_use_the_same_digest() {
    let digests = baseline();
    let project = Fixture::empty(CASE_PREVIOUS_FINGERPRINT_NEEDS_RECONFIRMATION);
    let output = project.run(cli::LIST_RULES, cli::JSON_OUTPUT);
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(rows.len(), digests.len());
    // The empty project has no database test evidence for file-only approvals.
    for row in rows {
        // Convert the JSON ordinal only after the catalog has been decoded.
        let number = u16::try_from(row[cli::NUMBER_KEY].as_u64().unwrap()).unwrap();
        // A repository reminder only admits the repository entry of the scope matrix.
        let available = SCOPES.into_iter().filter(|scope| {
            // Source policies accept all three scopes while reminders stay at the root.
            row[POLICY_KEY] == SOURCE_POLICY
                || (scope.kind == REPOSITORY && row[POLICY_KEY] == REPO_POLICY)
        });
        // Exercise each independently computed digest in every supported scope.
        for ScopeDigest { args, kind, path } in available {
            // Compare the compiled defaults with the runtime pin at this exact path.
            let pin = project.fingerprint(number, args);
            assert_eq!(
                pin,
                fingerprints::scoped_digest(&digests[&number], kind, path)
            );
        }
    }
}

#[test]
fn old_numeric_fingerprint_is_read_and_requires_explicit_reconfirmation() {
    let project = Fixture::from_project(CASE_PREVIOUS_FINGERPRINT_NEEDS_RECONFIRMATION);
    let old = project.read(PREVIOUS_LOCK_JSON);
    project.create(cli::LOCK_FILE, &old);
    let rows = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_6, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(rows.status.code(), Some(1), "{rows:?}");
    assert_eq!(project.read("boring.lock"), old);
    let rows: Vec<Value> = serde_json::from_slice(&rows.stdout).unwrap();
    assert_eq!(rows[0]["rule_number"], 6);
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["severity"], "stale");
    let pin = project.fingerprint(cli::NESTING_NUMBER, &[cli::FILE_FLAG, ADAPTER_RS]);
    const UNCONFIRMED: &[&[&str]] = &[
        &["6", "--file", "adapter.rs", "--reason", "New review"],
        &[
            "6",
            "--file",
            "adapter.rs",
            "--reason",
            "New review",
            "--fingerprint",
            "wrong",
        ],
    ];
    // Both an absent pin and a mismatched pin must preserve the original lock bytes.
    for command in UNCONFIRMED {
        // Verify the rejection before the next attempt can change the evidence.
        assert_eq!(project.run("exempt", command).status.code(), Some(2));
        assert_eq!(project.read("boring.lock"), old);
    }
    let approved = project.run(
        cli::EXEMPT,
        &[
            RULE_6,
            cli::FILE_FLAG,
            ADAPTER_RS,
            cli::REASON_FLAG,
            PRESERVE_THE_PROTOCOL_DISPATCH_GATES,
            cli::FINGERPRINT_FLAG,
            &pin,
        ],
    );
    assert!(approved.status.success(), "{approved:?}");
    assert!(project.run("check", &["--rule", "6"]).status.success());
}

#[test]
fn presentation_and_installation_cannot_revoke_reviews() {
    let before = baseline();
    // Changing only presentation or installation code should preserve every review.
    for path in [
        SRC_MAIN_RS,
        SRC_FUNCS_FOR_INIT_RS,
        SRC_FUNCS_FOR_CHECK_CLI_RS,
        SRC_RULES_RS,
        BUILD_SUPPORT_RULE_CATALOG_RS,
    ] {
        // Compare each edit independently to identify the exact accidental dependency.
        assert_eq!(
            changed(&before, &change_file(path)),
            Vec::<u16>::new(),
            "{path}"
        );
    }
    assert_eq!(
        changed(&before, &change_file("src/check_scripts.rs")),
        (31..=43).chain([108]).collect::<Vec<_>>()
    );
    assert_eq!(
        changed(&before, &change_file("src/check_reminders.rs")),
        [28, 44, 49, 52, 67, 72, 74, 76, 79, 106, 107]
    );
    assert_eq!(
        changed(&before, &change_file("src/rules/scope.rs")).len(),
        before.len()
    );
    // Parsing and loading the same project policy affect exactly the worktree consumers.
    assert_eq!(
        changed(&before, &change_file("src/config.rs")),
        changed(&before, &change_file("src/check_config.rs"))
    );
    assert!(changed(&before, &change_file("src/config.rs")).contains(&6));
    assert!(!changed(&before, &change_file("src/config.rs")).contains(&1));
    let staged = changed(&before, &change_file(SRC_GIT_WORKTREE_STAGED_RS));
    assert!(staged.contains(&6) && !staged.contains(&97));
}

#[test]
fn stale_lock_blocks_silent_unselected_and_staged_checks() {
    let project = Fixture::from_project(CASE_STALE_WITHOUT_SOURCE);
    project.create(cli::LOCK_FILE, project.read(OLD_JSON));
    project.stage(&[cli::LOCK_FILE]);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_6], cli::FINDINGS);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|r| r["severity"] == "stale"));
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("2 stale exemptions across 2 rules")
    );
    assert_eq!(rows[0]["impact"], "renewal_required");
    assert_eq!(rows[1]["impact"], "removal_required");
    assert_eq!(rows[1]["rule_number"], 999);
    assert_eq!(rows[0]["evidence"]["affected_rules"], 2);
    assert!(rows[0]["evidence"]["changed_inputs"].is_null());
    assert!(rows[1]["suggestion"].as_str().unwrap().contains("Remove"));
    project.revise(cli::LOCK_FILE, EMPTY_LOCK);
    assert!(project.check_json(&["--rule", "6"], 0).is_empty());
    assert_eq!(project.check_json(&["--staged", "--rule", "6"], 1).len(), 2);
}

#[test]
fn genuine_shared_input_change_gives_structural_advice() {
    let project = Fixture::empty(CASE_SHARED_CHANGE);
    let maps = fingerprints::inputs(catalog::RULES, |path| {
        // Recreate the prior dependency map without changing the live detector.
        let mut bytes = source(path)?;
        // Only the shared Rust detector differs from the reviewed checkout.
        if path == SRC_RUST_RS {
            // Leave a byte-level difference that can be attributed to this specific input.
            bytes.extend_from_slice(PRIOR_REVISION);
        }
        Ok(bytes)
    }) // boring:reason[51] The callback retains the byte buffer until the selected edit is complete and then transfers it to the hasher.
    .unwrap();
    let old = &maps[&cli::NESTING_NUMBER];
    let pin = fingerprints::scoped_digest(&fingerprints::digest(old), REPOSITORY, EMPTY);
    let record = serde_json::json!([{"number":6,"scope":{"kind":"repository"},"inputs":old,"fingerprint":pin,"reason":"Old dispatch."}]);
    project.create(cli::LOCK_FILE, record.to_string());
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_6], cli::FINDINGS);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["evidence"]["recorded"], pin);
    assert_eq!(
        rows[0]["evidence"]["current"],
        project.fingerprint(cli::NESTING_NUMBER, &["--repository"])
    );
    assert!(rows[0]["cause"].as_str().unwrap().contains("src/rust.rs"));
    assert!(
        rows[0]["suggestion"]
            .as_str()
            .unwrap()
            .contains("extracting")
    );
    assert!(
        String::from_utf8(project.run_nesting_check(&[]).stdout)
            .unwrap()
            .contains("Preserve real dependencies")
    );
}

#[test]
fn a_live_parent_cannot_hide_a_stale_child_or_renew_it() {
    let project = Fixture::from_project(CASE_PREVIOUS_FINGERPRINT_NEEDS_RECONFIRMATION);
    project.create(cli::LOCK_FILE, project.read(PREVIOUS_LOCK_JSON));
    assert!(
        project
            .run(
                "exempt",
                &[
                    "6",
                    "--repository",
                    "--reason",
                    "Repository-wide nesting policy"
                ]
            )
            .status
            .success()
    );
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_6], cli::FINDINGS);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[1]["severity"], "stale");
    let lock = project.read(cli::LOCK_FILE);
    let pin = project.fingerprint(cli::NESTING_NUMBER, &[cli::REPOSITORY_FLAG]);
    let result = project.run(
        cli::EXEMPT,
        &[
            RULE_6,
            cli::FILE_FLAG,
            ADAPTER_RS,
            cli::REASON_FLAG,
            PROTOCOL_DISPATCH,
            cli::FINGERPRINT_FLAG,
            &pin,
        ],
    );
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(project.read("boring.lock"), lock);
}

#[test]
fn unknown_dependency_groups_fail_the_build() {
    let bad = Rule {
        sources: &[MISSING_GROUP],
        ..*catalog::RULES.first().unwrap()
    };

    // Reject missing groups before the builder can emit a digest with incomplete coverage.
    assert!(
        fingerprints::compute(&[bad], source)
            .unwrap_err()
            .to_string()
            .contains("@missing")
    );
}
