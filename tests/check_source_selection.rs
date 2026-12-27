//! All standalone source commands must respect the same directory boundary.
pub mod cli;
use cli::Fixture;
use serde_json::Value;

const PROJECT: &str = "prune-before-reading";
const RUST: &str = "cases/nested/type_invalid.rs";
const PYTHON: &str = "cases/nested/invalid.py";
const VISIBLE: &str = "cases-old/type_visible.rs";
const MISSING: &str = "absent-ruff";
const OTHER_COMMANDS: &[&str] = &[
    cli::CHECK_RUST_STRINGS,
    cli::CHECK_PYTHON_STRINGS,
    cli::CHECK_RUST_RESULTS,
    cli::CHECK_PYTHON_RESULTS,
    cli::CHECK_TUPLES,
    cli::CHECK_LOOP_USAGE,
    cli::CHECK_SQLX_QUERIES,
];
const COMMANDS: &[&str] = &[
    cli::CHECK_LITERALS,
    cli::CHECK_INTENT_COMMENTS,
    cli::CHECK_NESTING,
    cli::CHECK_RUST_LAYOUT,
];

#[test]
fn default_discovery_keeps_the_similarly_named_directory() {
    let project = Fixture::from_project(PROJECT);
    // Every command has at least one reviewable site in the retained Rust file.
    for command in COMMANDS {
        // A parse error here would indicate the command opened an excluded file.
        let output = project.run(command, cli::JSON_OUTPUT);
        assert_eq!(
            output.status.code(),
            Some(cli::FINDINGS),
            "{command} {output:?}"
        );
        let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert!(!rows.is_empty(), "{command}");
        assert!(
            rows.iter().all(|row| row["path"] == VISIBLE),
            "{command} {rows:?}"
        );
    }
}

#[test]
fn explicit_paths_cannot_reintroduce_excluded_sources() {
    let project = Fixture::from_project(PROJECT);
    // A selection emptied by pruning must not fall back to scanning the entire repository.
    for command in COMMANDS.iter().chain(OTHER_COMMANDS) {
        // Include both languages to exercise mixed-language selectors.
        let output = project.run(command, &[cli::FORMAT_FLAG, cli::JSON, RUST, PYTHON]);
        assert!(output.status.success(), "{command} {output:?}");
        assert!(
            serde_json::from_slice::<Vec<Value>>(&output.stdout)
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn excluded_python_files_never_reach_ruff() {
    let project = Fixture::from_project(PROJECT);
    // The unavailable executable proves that no Ruff subprocess is needed for either scan.
    for files in [&[][..], &[PYTHON][..]] {
        // A default scan and a direct request both have zero eligible Python files.
        let args = [
            &[cli::FORMAT_FLAG, cli::JSON, cli::RUFF_FLAG, MISSING][..],
            files,
        ]
        .concat();
        let output = project.run(cli::CHECK_PYTHON_TYPES, &args);
        assert!(output.status.success(), "{output:?}");
        assert!(
            serde_json::from_slice::<Vec<Value>>(&output.stdout)
                .unwrap()
                .is_empty()
        );
    }
}
