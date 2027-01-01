use super::{test_support_for_worktree::*, *};
const UNTRACKED: &[&str] = &["ls-files", "--others", "-z"];
const SKIP: &str = "fixtures";
const INPUT: &str = "fixtures/a.py";
const SIBLING: &str = "fixtures-old/a.py";
#[test]
fn prefix_sibling_is_not_excluded() {
    let temp = repo();
    write(temp.path(), SIBLING);
    write(temp.path(), INPUT);
    let bytes = scan_git(temp.path(), UNTRACKED, &[], &[SKIP.into()]).unwrap();
    assert_eq!(bytes, b"fixtures-old/a.py\0");
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn skip_only_exact_directories(name in "[a-z]{1,10}") {
        let temp = repo();
        let sibling = format!("{name}-backup/a.py");
        write(temp.path(),&sibling);
        write(temp.path(),&format!("{name}/a.py"));
        let bytes = scan_git(temp.path(),UNTRACKED,&[],&[name.into()]).unwrap();
        assert_eq!(bytes,format!("{sibling}\0").as_bytes());
    }
}

// APFS rejects malformed UTF-8 at directory creation. Linux preserves native bytes.
#[cfg(target_os = "linux")]
#[test]
fn exclusion_keeps_native_bytes_distinct_from_replacement_characters() {
    use std::os::unix::ffi::OsStrExt;
    const RAW: &[u8] = b"bad-\xff";
    const SIBLING_PATH: &str = "bad-�/sibling.rs";
    const CHILD: &str = "input.rs";
    const CONTENT: &str = "fn sample() {}";
    let temp = repo();
    let excluded = PathBuf::from(std::ffi::OsStr::from_bytes(RAW));
    let folder = temp.path().join(&excluded);
    fs::create_dir(&folder).unwrap();
    std::io::Write::write_all(
        &mut fs::File::create_new(folder.join(CHILD)).unwrap(),
        CONTENT.as_bytes(),
    )
    .unwrap();
    write(temp.path(), SIBLING_PATH);
    let bytes = scan_git(temp.path(), UNTRACKED, &[], &[excluded]).unwrap();
    assert_eq!(bytes, "bad-�/sibling.rs\0".as_bytes());
}
