use super::{test_support_for_worktree::*, *};
const TARGET: &str = ".sqlx/query.json";
const ROOT: &str = ".sqlx";
const FIXTURE: &str = "tests/projects/old/.sqlx/query.json";
const OTHER: &str = ".sqlx-old/query.json";
const NEW: &str = ".sqlx/untracked.json";

#[test]
fn root_cache_excludes_fixtures_siblings_and_untracked_files() {
    let temp = repo();
    write(temp.path(), TARGET);
    write(temp.path(), FIXTURE);
    write(temp.path(), OTHER);
    stage(temp.path());
    write(temp.path(), NEW);
    let files = tracked_selection(temp.path(), &[Path::new(ROOT)], &[]).unwrap();
    assert_eq!(files, [PathBuf::from(TARGET)].into());
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn both_selection_and_exclusion_are_literal(name in "[a-z]{1,9}") {
        let temp = repo();
        let directory = format!("cache[{name}]");
        let keep = format!("{directory}/live/data");
        let skip = format!("{directory}/[old]");
        write(temp.path(), &keep);
        write(temp.path(), &format!("{skip}/data"));
        write(temp.path(), &format!("cache{}/live/data", &name[..1]));
        stage(temp.path());
        let paths = tracked_selection(temp.path(), &[Path::new(&directory)], &[skip.into()]).unwrap();
        assert_eq!(paths, [PathBuf::from(keep)].into());
    }
}
