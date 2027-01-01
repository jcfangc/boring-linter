//! Verify deletion context and index isolation through the public CLI.
pub mod cli;
const PURPOSE: &str = "patch";
const FILE: &str = "a b.py";
const PATCH: &str = "--patch-only";
const RULE: &str = "23";
const BEFORE: &str = "a = 111\nb = 222\nmarker = None\nc = 333\nd = 444\n";
const AFTER: &str = "a = 111\nb = 222\nc = 333\nd = 444\n";
#[test]
fn deletion_keeps_only_neighbors_in_selected_snapshot() {
    let repo = cli::Fixture::empty(PURPOSE);
    repo.create(FILE, BEFORE);
    repo.stage(&[FILE]);
    assert!(
        std::process::Command::new("git")
            .current_dir(repo.path())
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-qm",
                "baseline"
            ])
            .status()
            .unwrap()
            .success()
    );
    repo.revise(FILE, AFTER);
    let args = &[PATCH, cli::RULE_FLAG, RULE];
    let rows = repo.check_json(args, cli::FINDINGS);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["line"], 2);
    assert_eq!(rows[1]["line"], 3);
    repo.stage(&[FILE]);
    repo.revise(FILE, BEFORE);
    assert_eq!(
        repo.check_json(&[PATCH, "--staged", cli::RULE_FLAG, RULE], cli::FINDINGS),
        rows
    );
    assert!(repo.check_json(args, cli::SUCCESS).is_empty());
}
