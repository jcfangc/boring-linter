//! Lexical aliases share a key without canonicalizing symlink names.
use super::{Path, ruff_path_key};
const PLAIN: &str = "src/job.py";
const ALIAS: &str = "./src/nested/../job.py";
#[test]
fn normalization_does_not_require_existence() {
    assert_eq!(
        ruff_path_key(Path::new(PLAIN)).unwrap(),
        ruff_path_key(Path::new(ALIAS)).unwrap()
    );
}
proptest::proptest! {
    #[test]
    fn aliases_collapse_but_distinct_leaves_do_not(n in 0..12usize,stem in "[a-z]{1,9}"){
        let relative=format!("{}{stem}.py","sub/../".repeat(n));
        let key=ruff_path_key(Path::new(&relative)).unwrap();
        assert_eq!(key,std::env::current_dir().unwrap().join(format!("{stem}.py")));
        assert_ne!(key,ruff_path_key(Path::new(&format!("{stem}_other.py"))).unwrap());
        assert_eq!(key,ruff_path_key(&key).unwrap());
    }
}
