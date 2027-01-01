//! Build disposable repositories for Git queries and isolate cwd-dependent tests.
use super::*;
const INIT: &[&str] = &["init", "-q"];
const ADD: &[&str] = &["add", "."];
const SAMPLE: &str = "sample.rs";
const DATA: &str = "fn sample() {}";
const NESTED: &str = "deep/nested";
const CHILD: &str = "BORING_TEST_WORKTREE_CHILD";
const ARG: &str = "--exact";
const TEST: &str = "git_worktree::test_support_for_worktree::check_child";
const PASSED: &str = "1 passed";
const DISCOVER: &str = "discover";
const ROOT_ONLY: &str = "root";
const MODE: &str = "BORING_TEST_WORKTREE_MODE";
const DIR: &str = "GIT_DIR";
const INDEX: &str = "GIT_INDEX_FILE";
const TREE: &str = "GIT_WORK_TREE";

pub(super) fn repo() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    let output = git_command(temp.path())
        .env_remove(DIR)
        .env_remove(INDEX)
        .env_remove(TREE)
        .args(INIT)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    temp
}
pub(super) fn write(root: &Path, name: &str) -> PathBuf {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::io::Write::write_all(&mut fs::File::create_new(&path).unwrap(), DATA.as_bytes()).unwrap();
    path
}
pub(super) fn stage(root: &Path) {
    let output = git_command(root)
        .env_remove(DIR)
        .env_remove(INDEX)
        .env_remove(TREE)
        .args(ADD)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
pub(super) fn child(name: &str, discover: bool) {
    let temp = repo();
    let sub = temp.path().join(name);
    fs::create_dir_all(&sub).unwrap();
    write(&sub, SAMPLE);
    // The child can exercise public cwd-based APIs without racing other tests.
    let mode = if discover {
        // Check both the root and selected files.
        DISCOVER
    } else {
        // Root location alone is under test.
        ROOT_ONLY
    };
    let output = Command::new(std::env::current_exe().unwrap())
        .current_dir(sub)
        .env_remove(DIR)
        .env_remove(INDEX)
        .env_remove(TREE)
        .env(CHILD, temp.path())
        .env(MODE, mode)
        .args([ARG, TEST])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains(PASSED));
}
#[test]
fn check_child() {
    // A normal test invocation has no parent fixture.
    let Some(root) = std::env::var_os(CHILD) else {
        // Re-enter only this test from an isolated cwd.
        child(NESTED, true);
        return;
    };
    let expected = fs::canonicalize(root).unwrap();
    assert_eq!(Worktree::root().unwrap(), expected);
    // Verify relative selectors resolve from the nested caller.
    if std::env::var(MODE).unwrap() == DISCOVER {
        // The returned source list must still be root relative.
        let tree = Worktree::discover(Some(&[SAMPLE.into()])).unwrap();
        assert_eq!(tree.root, expected);
        assert_eq!(tree.sources.len(), 1);
        assert!(
            tree.sources.contains(
                std::env::current_dir()
                    .unwrap()
                    .canonicalize()
                    .unwrap()
                    .join(SAMPLE)
                    .strip_prefix(expected)
                    .unwrap()
            )
        );
    }
}
