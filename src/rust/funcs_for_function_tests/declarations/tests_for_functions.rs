//! Assign test names only after collecting every declaration in a module.
use super::functions;
const COLLISION: &str = "impl A {fn run(){}} impl B {fn run(){}} fn a_run() {}";
#[test]
fn qualified_names_can_still_conflict_with_a_free_function() {
    let file = syn::parse_file(COLLISION).unwrap();
    let claims = functions(&file.items);
    assert!(claims.iter().map(|f| f.unique).eq([false, true, false]));
}
proptest::proptest! {
    #[test]
    fn same_named_methods_use_owners_only_when_needed(count in 1..9usize) {
        let source=(0..count).map(|i|format!("impl T{i} {{ fn run() {{}} }}")).collect::<String>();
        let file=syn::parse_file(&source).unwrap();
        let claims=functions(&file.items);
        assert_eq!(claims.len(),count);
        for (i,claim) in claims.iter().enumerate() {
            assert!(claim.unique);
            let expected=if count==1 {"tests_for_run".to_owned()} else {format!("tests_for_t{i}_run")};
            assert_eq!(claim.module,expected);
        }
    }
}
