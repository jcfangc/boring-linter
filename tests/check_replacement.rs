//! Verify rejected operations preserve every affected name and byte in private scratch space.
pub mod cli;
use cli::{
    Fixture,
    replacement::{ReplaceIntent::ReviseFixture, replace_checked},
};
use std::{fs, io::Write, os::unix::fs::symlink};

const A: &str = "a";
const B: &str = "b";
const DATA: &str = "protected";
const CHANGE: &[u8] = b"x";
const NAME: &str = "revision";
const LINK: &str = "link";
const ESCAPE: &str = "link/a";
const EMPTY: &str = "";

fn seed() -> Fixture {
    let f = Fixture::empty(NAME);
    f.create_new(A, DATA.as_bytes()).unwrap();
    f
}

#[test]
fn empty_collision_preserves_both_names() {
    let f = seed();
    f.create_new(B, EMPTY.as_bytes()).unwrap();
    assert!(f.create_new(B, CHANGE).is_err());
    assert!(f.move_new(A, B).is_err());
    assert_eq!(f.read(A), DATA);
    assert_eq!(f.read(B), EMPTY);
}

#[test]
fn identical_content_cannot_transfer_a_permit() {
    let f = seed();
    f.create_new(B, DATA.as_bytes()).unwrap();
    assert!(
        // Check the actual permission and snapshot against the named target.
        replace_checked(
            ReviseFixture,
            f.permit(A).unwrap(),
            f.version(B).unwrap(),
            CHANGE
        )
        .is_err()
    );
    assert_eq!(f.read(A), DATA);
    assert_eq!(f.read(B), DATA);
}

#[test]
fn same_name_same_bytes_different_inode() {
    let f = seed();
    let v = f.version(A).unwrap();
    let p = f.permit(A).unwrap();
    f.move_new(A, B).unwrap();
    f.create_new(A, DATA.as_bytes()).unwrap();
    assert!(replace_checked(ReviseFixture, p, v, CHANGE).is_err());
    assert_eq!(f.read(A), DATA);
    assert_eq!(f.read(B), DATA);
}

#[test]
fn stale_content_on_same_inode() {
    let f = seed();
    let v = f.version(A).unwrap();
    let p = f.permit(A).unwrap();
    fs::OpenOptions::new()
        .append(true)
        .open(f.path().join(A))
        .unwrap()
        .write_all(CHANGE)
        .unwrap();
    assert!(replace_checked(ReviseFixture, p, v, CHANGE).is_err());
    assert_eq!(f.read(A), format!("{DATA}x"));
}

#[test]
fn new_hardlink_invalidates_issued_permission() {
    let f = seed();
    let v = f.version(A).unwrap();
    let p = f.permit(A).unwrap();
    fs::hard_link(f.path().join(A), f.path().join(B)).unwrap();
    assert!(replace_checked(ReviseFixture, p, v, CHANGE).is_err());
    assert!(f.permit(B).is_err());
    assert_eq!(f.read(A), DATA);
    assert_eq!(f.read(B), DATA);
}

#[test]
fn file_links_ancestor_links_and_escape_fail_closed() {
    let victim = seed();
    let f = Fixture::empty(NAME);
    let target = victim.path().join(A);
    symlink(&target, f.path().join(A)).unwrap();
    symlink(victim.path(), f.path().join(LINK)).unwrap();
    let relative = format!(
        "../{}/a",
        victim.path().file_name().unwrap().to_str().unwrap()
    );
    // All paths resolve to one real sentinel if the boundary fails.
    for path in [A, ESCAPE, &relative, target.to_str().unwrap()] {
        // Neither observation nor mutation may follow this route.
        assert!(f.permit(path).is_err());
        assert!(f.version(path).is_err());
        assert!(f.create_new(path, CHANGE).is_err());
        assert_eq!(victim.read(A), DATA);
    }
    assert!(f.create_new("link/missing", CHANGE).is_err());
    assert!(!victim.path().join("missing").exists());
}

#[test]
fn locked_file_remains_untouched() {
    let f = seed();
    let held = fs::File::open(f.path().join(A)).unwrap();
    held.try_lock().unwrap();
    assert!(
        // Check the actual permission and snapshot against the named target.
        replace_checked(
            ReviseFixture,
            f.permit(A).unwrap(),
            f.version(A).unwrap(),
            CHANGE
        )
        .is_err()
    );
    assert_eq!(f.read(A), DATA);
}

#[test]
fn confirmed_revision_can_shrink_and_grow() {
    let f = seed();
    // Every revision must take a fresh snapshot and permission.
    for text in [EMPTY, DATA] {
        // Check the actual permission and snapshot against the named target.
        replace_checked(
            ReviseFixture,
            f.permit(A).unwrap(),
            f.version(A).unwrap(),
            text.as_bytes(),
        )
        .unwrap();
        assert_eq!(f.read(A), text);
    }
}

const COMPILE: &str = "compile-contract";
const MODULE: &str = "replacement.rs";
const SOURCE: &str = include_str!("cli/test_support_for_cli/replacement.rs");
const CARGO: &str = "cargo";
const CHECK_ARGS: &[&str] = &["check", "--offline", "--message-format=json"];
const CODES: &[&str] = &["E0061", "E0308", "E0382"];
const MESSAGE: &str = "message";
const CODE: &str = "code";
const ERROR_PREFIX: char = 'E';

#[test]
fn compiler_rejects_missing_swapped_and_reused_proofs() {
    let project = Fixture::from_project(COMPILE);
    project.create_new(MODULE, SOURCE.as_bytes()).unwrap();
    let output = std::process::Command::new(CARGO)
        .current_dir(project.path())
        .args(CHECK_ARGS)
        .output()
        .unwrap();
    assert!(!output.status.success());
    // boring:reason[24] Compare all compiler errors in this three-function project to exclude unrelated failures.
    let mut codes: Vec<_> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| {
            // Cargo also emits artifact messages without a compiler diagnostic.
            let item: serde_json::Value = serde_json::from_str(line).unwrap();
            item[MESSAGE][CODE][CODE]
                .as_str()
                .filter(|s| s.starts_with(ERROR_PREFIX))
                .map(str::to_owned)
        })
        .collect();
    codes.sort();
    assert_eq!(codes, CODES, "{}", String::from_utf8_lossy(&output.stderr));
    // boring:reason[51] Sort all emitted error codes before checking the complete diagnostic set.
}

#[test]
fn creation_collision_never_authorizes_a_revision() {
    let project = seed();
    let result = std::panic::catch_unwind(|| project.create(A, CHANGE));
    assert!(result.is_err());
    assert_eq!(project.read(A), DATA);
}

#[test]
fn revision_never_creates_a_missing_target() {
    let project = seed();
    let result = std::panic::catch_unwind(|| project.revise(B, CHANGE));
    assert!(result.is_err());
    assert!(!project.path().join(B).try_exists().unwrap());
    assert_eq!(project.read(A), DATA);
}
