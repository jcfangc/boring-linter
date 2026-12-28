//! Parent checks must not consume source bytes belonging to an isolated fixture.
pub mod cli;

use cli::Fixture;

const PROJECT: &str = "skip-directories";
const POLICY: &str = "boring-linter.json";
const NESTING: &[&str] = &["--rule", "6"];
const INDEX: &[&str] = &["--rule", "6", "--staged"];
const TRACKED_RATIO: &[&str] = &["--rule", "30"];
const INPUT: &str = "tests/projects/sample/input.rs";
const EXPLICIT_INPUT: &[&str] = &["--rule", "6", INPUT];
const ALL: &[&str] = &["."];
const SUCCESS: i32 = 0;
const WARNING: i32 = 1;
const ALL_NESTED_FILES: usize = 5;
const DISABLED: &str = "{}";
const DRIVER: &str = "tests/driver.rs";
const SIBLING: &str = "tests/projects-old/adapter.rs";
const LITERAL_SIBLING: &str = "tests/d/input.rs";
const EXPECTED: &[&str] = &[LITERAL_SIBLING, DRIVER, SIBLING];
const PATH: &str = "path";
const INVALID: &[&str] = &[
    r#"{"skip_directories":["."]}"#,
    r#"{"skip_directories":["../other"]}"#,
    r#"{"skip_directories":["/"]}"#,
    r#"{"skip_directories":["tests//projects"]}"#,
    r#"{"files":[]}"#,
];
const BAD_INPUT: i32 = 2;
const BROKEN_SOURCE: &[u8] = &[0xff];

#[test]
fn only_the_named_subtrees_are_pruned_before_decoding() {
    let project = Fixture::from_project(PROJECT);
    project.revise(INPUT, BROKEN_SOURCE);
    project.stage(ALL);
    // Prefix collisions and Git metacharacters must leave siblings visible.
    for args in [NESTING, INDEX] {
        // Both snapshots must preserve all similarly named siblings.
        let rows = project.check_json(args, WARNING);
        assert!(
            rows.iter()
                .map(|row| row[PATH].as_str().unwrap())
                .eq(EXPECTED.iter().copied())
        );
    }
    assert!(project.check_json(EXPLICIT_INPUT, SUCCESS).is_empty());
    assert!(project.check_json(TRACKED_RATIO, SUCCESS).is_empty());
}

#[test]
fn policy_and_sources_use_the_same_snapshot() {
    let project = Fixture::from_project(PROJECT);
    project.stage(ALL);
    project.revise(POLICY, DISABLED);
    assert_eq!(project.check_json(NESTING, WARNING).len(), ALL_NESTED_FILES);
    assert_eq!(project.check_json(INDEX, WARNING).len(), EXPECTED.len());
    assert!(!project.check_json(TRACKED_RATIO, WARNING).is_empty());
}

#[test]
fn invalid_boundaries_fail_closed() {
    let project = Fixture::from_project(PROJECT);
    // Each malformed policy must fail before the first finding reaches stdout.
    for config in INVALID {
        // Replace the policy before checking the next malformed boundary.
        project.revise(POLICY, config);
        let output = project.run_nesting_check(&[]);
        assert_eq!(output.status.code(), Some(BAD_INPUT));
        assert!(output.stdout.is_empty());
    }
}

const CUSTOM_POLICY: &str = "tests/selection.json";
const CUSTOM_CONTENT: &str = r#"{"files":["driver.rs","projects/sample/input.rs"],"skip_directories":["tests/projects-old"]}"#;
const CUSTOM_ARGS: &[&str] = &["--rule", "6", "--config", CUSTOM_POLICY];
const CUSTOM_INDEX: &[&str] = &["--rule", "6", "--config", CUSTOM_POLICY, "--staged"];
const SELECTED: &[&str] = &[DRIVER, INPUT];

#[test]
fn explicit_config_replaces_defaults_and_keeps_directory_paths_root_relative() {
    let project = Fixture::from_project(PROJECT);
    project.create(CUSTOM_POLICY, CUSTOM_CONTENT);
    project.stage(ALL);
    project.revise(CUSTOM_POLICY, project.read(POLICY));
    // The staged selector includes the sample excluded by the default policy.
    let staged = project.check_json(CUSTOM_INDEX, WARNING);
    assert!(
        staged
            .iter()
            .map(|row| row[PATH].as_str().unwrap())
            .eq(SELECTED.iter().copied())
    );
    // The worktree policy lives below tests/ but still excludes tests/projects.
    let current = project.check_json(CUSTOM_ARGS, WARNING);
    assert!(
        current
            .iter()
            .map(|row| row[PATH].as_str().unwrap())
            .eq(EXPECTED.iter().copied())
    );
}

const PREVIOUS_CONFIG: &str = r#"{"files":["src/main.rs"],"max_shell_percent":20}"#;

#[test]
fn public_config_accepts_previous_json_without_implicit_exclusions() {
    let old: boring_linter::Config = serde_json::from_str(PREVIOUS_CONFIG).unwrap();
    assert_eq!(old.max_shell_percent, Some(20));
    assert_eq!(old.files.unwrap(), [std::path::Path::new("src/main.rs")]);
    assert!(old.skip_directories.is_empty());
    let new: boring_linter::Config = serde_json::from_str(CUSTOM_CONTENT).unwrap();
    assert_eq!(
        new.skip_directories,
        [std::path::Path::new("tests/projects-old")]
    );
}
