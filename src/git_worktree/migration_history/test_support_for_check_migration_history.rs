//! Isolate Git fixtures from the caller's index and working tree.
use super::Path;
use std::process::Command;
const GIT: &str = "git";
const DIRECTORY: &str = "GIT_DIR";
const WORKTREE: &str = "GIT_WORK_TREE";
const INDEX: &str = "GIT_INDEX_FILE";
const INIT: &[&str] = &["init", "-q", "-b", "main"];
const ADD: &[&str] = &["add", "."];
const COMMIT: &[&str] = &[
    "-c",
    "user.email=fixture@example.invalid",
    "-c",
    "user.name=Fixture",
    "-c",
    "commit.gpgsign=false",
    "commit",
    "-qm",
    "baseline",
];
const MIGRATIONS: &str = "migrations";
const INITIAL: &str = "migrations/initial.sql";
const QUERY: &str = "SELECT 1;\n";

pub(super) fn run(root: &Path, args: &[&str]) {
    let result = Command::new(GIT)
        .current_dir(root)
        .env_remove(DIRECTORY)
        .env_remove(WORKTREE)
        .env_remove(INDEX)
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

pub(super) fn repository() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    run(root, INIT);
    std::fs::create_dir(root.join(MIGRATIONS)).unwrap();
    std::fs::write(root.join(INITIAL), QUERY).unwrap();
    run(root, ADD);
    run(root, COMMIT);
    temp
}
