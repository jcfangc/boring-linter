//! The depth command reports syntax errors with repository-relative paths.
use super::{Format, NestingArgs, Worktree, run_nesting};
const SQL: &str = "a.sql";
const FILE: &str = "z.rs";
#[test]
fn sql_is_not_a_nesting_input() {
    let dir = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: dir.path().into(),
        sources: [SQL.into(), FILE.into()].into(),
    };
    let args = NestingArgs {
        files: Default::default(),
        format: Format::Json,
        max_depth: std::num::NonZeroUsize::MIN,
    };
    assert!(
        run_nesting(&tree, &args)
            .unwrap_err()
            .to_string()
            .starts_with(FILE)
    );
}
proptest::proptest! {
    #[test]
    fn invalid_syntax_never_passes_with_a_larger_limit(limit in 1..32usize,ext in "py|rs"){
        let dir=tempfile::tempdir().unwrap();
        let name=format!("bad.{ext}");
        std::fs::write(dir.path().join(&name),"(").unwrap();
        let tree=Worktree{root:dir.path().into(),sources:[name.clone().into()].into()};
        let args=NestingArgs{files:Default::default(),format:Format::Json,max_depth:limit.try_into().unwrap()};
        assert!(run_nesting(&tree,&args).unwrap_err().to_string().starts_with(&name));
    }
}
