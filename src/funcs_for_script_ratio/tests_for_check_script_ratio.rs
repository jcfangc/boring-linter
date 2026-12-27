//! Measure the tracked worktree content while excluding untracked counterweights.
use super::*;
use std::process::Command;
#[test]
fn git_errors_do_not_produce_a_clean_ratio() {
    let dir = tempfile::tempdir().unwrap();
    assert!(check_script_ratio(dir.path(), 50, &Default::default()).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn tracked_unstaged_lines_control_ratio(shell in 1..40usize,python in 1..40usize){
        let dir=tempfile::tempdir().unwrap();
        let root=dir.path();
        assert!(Command::new("git").current_dir(root).args(["init","-q"]).status().unwrap().success());
        std::fs::write(root.join("runner"),"#!/bin/bash\n").unwrap();
        std::fs::write(root.join("worker.py"),"pass\n".repeat(python)).unwrap();
        assert!(Command::new("git").current_dir(root).args(["add","-f","runner","worker.py"]).status().unwrap().success());
        std::fs::write(root.join("runner"),format!("#!/bin/bash\n{}","echo ok\n".repeat(shell))).unwrap();
        std::fs::write(root.join("ignored.py"),"pass\n".repeat(100)).unwrap();
        let result=check_script_ratio(root,50,&Default::default()).unwrap();
        assert!(result.applicable);
        assert_eq!(result.finding.is_some(),shell>python);
    }
}
