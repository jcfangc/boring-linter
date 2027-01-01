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

// Keep an append handle available for tests that change bytes after committing.
pub(super) struct Baseline {
    pub(super) temp: tempfile::TempDir,
    pub(super) file: std::fs::File,
}

pub(super) fn repository() -> tempfile::TempDir {
    baseline_with_file().temp
}

pub(super) fn baseline_with_file() -> Baseline {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    run(root, INIT);
    std::fs::create_dir(root.join(MIGRATIONS)).unwrap();
    let file = std::fs::File::create_new(root.join(INITIAL)).unwrap();
    std::io::Write::write_all(&mut &file, QUERY.as_bytes()).unwrap();
    // Close the writer before Git reads the directory entry size on Windows.
    drop(file);
    run(root, ADD);
    run(root, COMMIT);
    // Reopen only the fixture that was just committed, preserving its original bytes.
    let file = std::fs::OpenOptions::new()
        .append(true)
        .open(root.join(INITIAL))
        .unwrap();
    Baseline { temp, file }
}
