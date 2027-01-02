//! Each job and hook owns its call count even when commands share a script.
pub mod cli;
use cli::Fixture;
const MANY: &str = "multiple-entries";
const SINGLE: &str = "single-entry";
const ALL: &[&str] = &["."];
const RULE: &[&str] = &[cli::RULE_FLAG, "108"];
const WORKFLOW: &str = ".github/workflows/build.yml";
const COMMIT: &str = ".githooks/pre-commit";
const PUSH: &str = ".githooks/pre-push";
const JOBS: &[&str] = &[
    "duplicate",
    "composed",
    "chained",
    "sequential",
    "conditional",
];
const EXPECTED: usize = 7;
#[test]
fn duplicate_calls_survive_deduplication_for_script_reuse() {
    let project = Fixture::from_project(MANY);
    project.stage(ALL);
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(rows.len(), EXPECTED, "{rows:?}");
    // Each job is named even though both diagnostics refer to the same YAML file.
    for job in JOBS {
        // Keep the job name actionable when reviewing parallel tasks.
        assert!(
            rows.iter().any(|r| r[cli::PATH_KEY] == WORKFLOW
                && r[cli::CAUSE_KEY].as_str().unwrap().contains(job))
        );
    }
    assert!(rows.iter().any(|r| r[cli::PATH_KEY] == COMMIT));
    assert!(rows.iter().any(|r| r[cli::PATH_KEY] == PUSH));
}
#[test]
fn separate_jobs_and_environment_setup_do_not_add_calls() {
    let project = Fixture::from_project(SINGLE);
    project.stage(ALL);
    assert!(project.check_json(RULE, cli::SUCCESS).is_empty());
}

const PIPELINE: &str = include_str!("../.github/workflows/ci-release.yml");
const STEPS: &str = "steps";
const JOB_MAP: &str = "jobs";
const RUN: &str = "run";
const VALIDATE: &str = "validate";
const PIN: &str = "pin-version";
const RELEASE: &str = "github-release";
const JOB_COUNT: usize = 4;
const NATIVE: &str = "native";
const EXPECT_NATIVE: &str = "python scripts/main.py native";
const EXPECT_CI: &str = "python3 scripts/main.py ci --prepare";
const EXPECT_PIN: &str = "python3 scripts/main.py pin";
const EXPECT_RELEASE: &str = "python3 scripts/main.py release --prepare";
const COMMIT_ENTRY: &str = "#!/bin/sh\nexec python3 scripts/main.py pre-commit\n";
const PUSH_ENTRY: &str = "#!/bin/sh\nexec python3 scripts/main.py pre-push\n";

#[test]
fn repository_declarations_delegate_each_task_once() {
    let pipeline: serde_yaml_ng::Value = serde_yaml_ng::from_str(PIPELINE).unwrap();
    let jobs = &pipeline[JOB_MAP];
    assert_eq!(jobs.as_mapping().unwrap().len(), JOB_COUNT);
    let check = |key: &str, expected: &str| {
        // Native action steps may prepare a runner without adding a shell task.
        let steps = jobs[key][STEPS].as_sequence().unwrap();
        assert!(
            steps
                .iter()
                .filter_map(|step| step[RUN].as_str())
                .eq([expected]),
            "{key}"
        );
    };
    check(NATIVE, EXPECT_NATIVE);
    check(VALIDATE, EXPECT_CI);
    check(PIN, EXPECT_PIN);
    check(RELEASE, EXPECT_RELEASE);
    assert_eq!(include_str!("../.githooks/pre-commit"), COMMIT_ENTRY);
    assert_eq!(include_str!("../.githooks/pre-push"), PUSH_ENTRY);
}
