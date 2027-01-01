//! Run cwd-dependent Git operations in a temporary repository without changing the test runner's cwd.
use super::Path;
use std::process::Command;

const GIT: &str = "git";
const DIR: &str = "GIT_DIR";
const INDEX: &str = "GIT_INDEX_FILE";
const WORKTREE: &str = "GIT_WORK_TREE";
const INIT: &[&str] = &["init", "-q"];
const ADD: &[&str] = &["add", "."];
const CONFIG: &str = "config.json";
const BEFORE: &str = "staged";
const AFTER: &str = "working";
const SOURCE: &str = "file.py";
const SIBLING: &str = "other.rs";
const EXECUTE: &str = "git_worktree::staged::test_support_for_staged_files::check_fixture";
const EXACT: &str = "--exact";
const SELECT: &str = "BORING_TEST_STAGED_OPERATION";
const COUNT: &str = "BORING_TEST_STAGED_COUNT";
const DISCOVER: &str = "discover";
const OUTSIDE: &str = "outside";
const READ: &str = "read";

pub(super) fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new(GIT)
        .current_dir(root)
        .env_remove(DIR)
        .env_remove(INDEX)
        .env_remove(WORKTREE)
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim().into()
}

pub(super) fn repository() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    git(temp.path(), INIT);
    temp
}

/// Keep child-process wire names private to this test harness.
#[derive(Clone, Copy)]
pub(super) enum Operation {
    Discover,
    Outside,
    Read,
}

// boring:reason[50] The operation is a Copy tag with no associated payload.
pub(super) fn exercise(operation: Operation, count: usize) {
    // Encode only at the process boundary.
    let operation = match operation {
        // Explicit selectors in the current directory.
        Operation::Discover => DISCOVER,
        // Exclusions applied during Git discovery.
        Operation::Outside => OUTSIDE,
        // Policy bytes read independently of the source list.
        Operation::Read => READ,
    };
    let temp = repository();
    let root = temp.path();
    let child = root.join(BEFORE);
    {
        // Create the staged config before mutating the working copy.
        let mut config = std::fs::File::create_new(root.join(CONFIG)).unwrap();
        std::io::Write::write_all(&mut config, BEFORE.repeat(count).as_bytes()).unwrap();
        std::io::Write::write_all(
            &mut std::fs::File::create_new(root.join(SIBLING)).unwrap(),
            AFTER.as_bytes(),
        )
        .unwrap();
        std::fs::create_dir(&child).unwrap();
        std::io::Write::write_all(
            &mut std::fs::File::create_new(child.join(SOURCE)).unwrap(),
            BEFORE.as_bytes(),
        )
        .unwrap();
        // Windows updates directory entry sizes when the last writer closes.
        drop(config);
        git(root, ADD);
        // Append only to the pre-existing working copy after Git recorded the index.
        let mut config = std::fs::OpenOptions::new()
            .append(true)
            .open(root.join(CONFIG))
            .unwrap();
        std::io::Write::write_all(&mut config, AFTER.as_bytes()).unwrap();
    } // boring:reason[51] Each config writer is scoped to one side of the Git staging boundary.
    std::fs::remove_file(child.join(SOURCE)).unwrap();
    let result = Command::new(std::env::current_exe().unwrap())
        .current_dir(root)
        .env_remove(DIR)
        .env_remove(INDEX)
        .env_remove(WORKTREE)
        .env(SELECT, operation)
        .env(COUNT, count.to_string())
        .args([EXACT, EXECUTE])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"));
}

#[test]
fn check_fixture() {
    const SINGLE: usize = 1;
    // Cargo runs this test normally too. Enter an isolated child for that case.
    let Ok(operation) = std::env::var(SELECT) else {
        // The child must see the staged configuration despite the unstaged edit.
        exercise(Operation::Read, SINGLE);
        return;
    };
    let count = std::env::var(COUNT).unwrap().parse::<usize>().unwrap();
    let root = std::env::current_dir().unwrap();
    let subdir = Path::new(BEFORE);
    let path = subdir.join(SOURCE);
    // Use a fresh process for every cwd-sensitive operation.
    match operation.as_str() {
        // Repeated selectors must produce a single source.
        DISCOVER => {
            // boring:reason[24] Pass the generated number of duplicates in one bounded CLI selector slice.
            let selected = vec![path.clone(); count];
            let index = super::StagedFiles::discover(Some(&selected)).unwrap();
            assert_eq!(index.sources.len(), usize::from(count > 0));
            assert!(index.sources.iter().all(|entry| entry.path == path));
        }
        // Directory pruning cannot suppress the unrelated sibling.
        OUTSIDE => {
            // boring:reason[24] Test duplicate exclusions as one bounded slice passed to Git.
            let skip = vec![subdir.to_owned(); count];
            let index = super::StagedFiles::discover_outside(None, &skip).unwrap();
            assert_eq!(index.sources.len(), 1 + usize::from(count == 0));
            assert!(
                index
                    .sources
                    .iter()
                    .any(|entry| entry.path == Path::new(SIBLING))
            );
        }
        // Read original bytes even when the staged blob is empty.
        READ => assert_eq!(
            super::StagedFiles::read_config(&root, Path::new(CONFIG))
                .unwrap()
                .unwrap(),
            BEFORE.repeat(count).as_bytes()
        ),
        // Reject a misspelled test operation instead of skipping the assertion.
        _ => unreachable!(),
    }
}
