mod test_support_for_cli;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

mod fingerprints {
    include!("../build_support/funcs_for_rule_fingerprints.rs");
}
include!("../build_support/rule_catalog.rs");

fn source(path: &str) -> io::Result<Vec<u8>> {
    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
}

fn baseline() -> BTreeMap<u16, String> {
    fingerprints::compute(catalog::RULES, source).unwrap()
}

fn changed(before: &BTreeMap<u16, String>, after: &BTreeMap<u16, String>) -> Vec<u16> {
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
        let mut bytes = source(name)?;
        if name == path {
            bytes.extend_from_slice(b"\n// Source change.\n");
        }
        Ok(bytes)
    })
    .unwrap()
}

#[test]
fn independent_rules_share_only_their_declared_dependencies() {
    let before = baseline();
    for (file, expected) in [
        ("src/rust/funcs_for_forwarding.rs", 68),
        ("src/rust/funcs_for_single_field_structs.rs", 69),
        ("src/funcs_for_nesting_cli.rs", 6),
        ("src/database/query_materialization.rs", 86),
        ("src/database/implicit_actions.rs", 87),
        ("src/database/lock_scope.rs", 90),
        ("src/rust/funcs_for_database_tests/concurrency.rs", 92),
        ("src/rust/funcs_for_database_tests/isolation.rs", 96),
        ("templates/cargo_runner.py", 97),
        ("templates/cargo_config.toml", 97),
        ("src/funcs_for_init.rs", 97),
    ] {
        assert_eq!(changed(&before, &change_file(file)), [expected], "{file}");
    }
    let shared = changed(
        &before,
        &change_file("src/general/funcs_for_reason_number.rs"),
    );
    assert!(shared.contains(&68) && shared.contains(&69));
    assert!(!shared.contains(&6));
    // Registration alone is not a semantic dependency.
    assert_eq!(before, change_file("src/rules/catalog.rs"));
}

#[test]
fn transitive_inputs_and_shared_exports_revoke_their_consumers() {
    let before = baseline();
    for (file, consumers) in [
        (
            "src/rust/funcs_for_cargo_metadata.rs",
            [15, 27, 45, 61].as_slice(),
        ),
        (
            "src/funcs_for_script_reuse.rs",
            [31, 32, 33, 34, 43].as_slice(),
        ),
        ("src/funcs_for_ruff.rs", [11, 19, 20, 21, 34, 43].as_slice()),
        (
            "src/rust/funcs_for_cargo_project.rs",
            [44, 45, 49, 52].as_slice(),
        ),
        ("src/funcs_for_source_scan.rs", [6, 67, 68, 69].as_slice()),
        (
            "src/database/actions.rs",
            [82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93].as_slice(),
        ),
        ("src/database/upsert.rs", [82, 93].as_slice()),
        (
            "src/database/update_evidence.rs",
            [88, 89, 91, 92].as_slice(),
        ),
        ("src/database/shared_writes.rs", [91, 92].as_slice()),
        ("src/rust/funcs_for_function_tests.rs", [94, 95].as_slice()),
        (
            "src/rust/funcs_for_function_tests/properties.rs",
            [95].as_slice(),
        ),
        (
            "src/rust/funcs_for_database_tests/test_modules.rs",
            [61, 62, 63, 92, 94, 95, 96].as_slice(),
        ),
        ("src/database/write_clauses.rs", [83, 84, 85].as_slice()),
        (
            "src/database/operation_path.rs",
            [70, 71, 73, 84, 91, 92].as_slice(),
        ),
        ("src/rust.rs", [5, 6, 15, 68, 69].as_slice()),
        ("src/python.rs", [6, 7, 23, 31].as_slice()),
    ] {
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
    let mut added = catalog::RULES.to_vec();
    let mut rule = *added.iter().find(|rule| rule.number == 69).unwrap();
    rule.number = 1000;
    rule.code = "ANOTHER_NUMERIC_SELECTOR";
    added.push(rule);
    let after = fingerprints::compute(&added, source).unwrap();
    assert!(changed(&before, &after).is_empty());
    assert_eq!(after[&rule.number], before[&69]);
}

#[test]
fn literal_policy_and_default_parameters_are_bound_to_the_rule() {
    let before = baseline();
    let index = catalog::RULES.iter().position(|r| r.number == 6).unwrap();
    let original = catalog::RULES[index];
    for altered in [
        Rule {
            init: "changed_initializer",
            ..original
        },
        Rule {
            requirements: "A changed requirement.",
            ..original
        },
        Rule {
            policy: "FileOnly",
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
        let mut definitions = catalog::RULES.to_vec();
        definitions[index] = altered;
        let after = fingerprints::compute(&definitions, source).unwrap();
        assert_eq!(changed(&before, &after), [6]);
    }
}

#[test]
fn build_reads_each_dependency_only_once_and_requires_all_of_them() {
    let mut reads = BTreeMap::<String, usize>::new();
    let result = fingerprints::compute(catalog::RULES, |path| {
        *reads.entry(path.to_owned()).or_default() += 1;
        source(path)
    })
    .unwrap();
    assert_eq!(result, baseline());
    assert!(reads.values().all(|&count| count == 1));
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
        let bytes = source(path)?;
        if !matches!(path, "Cargo.toml" | "Cargo.lock") {
            return Ok(bytes);
        }
        if path == "Cargo.toml" {
            let version = env!("CARGO_PKG_VERSION");
            let original = String::from_utf8(bytes).unwrap();
            return Ok(original
                .replacen(
                    &format!("version = \"{version}\""),
                    "version = \"999.1.0\"",
                    1,
                )
                .into_bytes());
        }
        let version = env!("CARGO_PKG_VERSION");
        let original = String::from_utf8(bytes).unwrap();
        let start = format!("name = \"boring-linter\"\nversion = \"{version}\"");
        assert!(original.contains(&start));
        Ok(original
            .replace(&start, "name = \"boring-linter\"\nversion = \"999.1.0\"")
            .into_bytes())
    })
    .unwrap();
    assert_eq!(before, after);
    let dependency = fingerprints::compute(catalog::RULES, |path| {
        let bytes = source(path)?;
        if path != "Cargo.toml" {
            return Ok(bytes);
        }
        let original = String::from_utf8(bytes).unwrap();
        assert!(original.contains("features = [\"full\", \"visit\"]"));
        Ok(original
            .replace(
                "features = [\"full\", \"visit\"]",
                "features = [\"full\", \"visit\", \"visit-mut\"]",
            )
            .into_bytes())
    })
    .unwrap();
    assert_eq!(changed(&before, &dependency).len(), before.len());
}

#[test]
fn compiled_catalog_and_runtime_scope_use_the_same_digest() {
    let digests = baseline();
    for (args, kind, path) in [
        (vec!["--repository"], "repository", ""),
        (vec!["--directory", "src"], "directory", "src"),
        (vec!["--file", "src/lib.rs"], "file", "src/lib.rs"),
    ] {
        let output = cli()
            .args(["rules", "--format", "json"])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let rules: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert!(!rules.is_empty());
        for rule in rules {
            let number = rule["number"].as_u64().unwrap() as u16;
            assert_eq!(
                rule["fingerprint"],
                fingerprints::scoped_digest(&digests[&number], kind, path)
            );
        }
    }
}

#[test]
fn old_numeric_fingerprint_is_read_and_requires_explicit_reconfirmation() {
    let project = Fixture::from_project("previous-fingerprint-needs-reconfirmation");
    let old = project.read("previous-lock.json");
    project.write("boring.lock", &old);
    let rows = project.run("check", &["--rule", "6", "--format", "json"]);
    assert_eq!(rows.status.code(), Some(1), "{rows:?}");
    assert_eq!(project.read("boring.lock"), old);
    let rows: Vec<Value> = serde_json::from_slice(&rows.stdout).unwrap();
    assert_eq!(rows[0]["rule_number"], 6);
    assert_eq!(rows[0]["severity"], "review");
    let approved = project.run(
        "exempt",
        &[
            "6",
            "--file",
            "adapter.rs",
            "--reason",
            "Preserve the protocol dispatch gates.",
        ],
    );
    assert!(approved.status.success(), "{approved:?}");
    assert!(project.run("check", &["--rule", "6"]).status.success());
}
