//! An explanation applies to a policy and a source anchor together.
use super::{LineReasons, Scan};
use std::path::Path;
const FILE: &str = "src/lib.rs";
const QUERY: &str = "fn f(){ sqlx::query(\n\"SELECT 1\"); }";
const ARG: usize = 2;
#[test]
fn static_review_points_to_the_argument() {
    let site = Scan::parse(QUERY).unwrap().sites.pop().unwrap();
    let row = site
        .diagnostic(Path::new(FILE), &LineReasons::default())
        .unwrap();
    assert_eq!(row.line, ARG);
    assert_eq!(row.rule, "SQLX_STATIC_RUNTIME_QUERY");
}
proptest::proptest! {
    #[test]
    fn policy_must_match_at_either_anchor(number in 15..18u16, at_call in proptest::bool::ANY) {
        let site=Scan::parse("fn f(){\nsqlx::query(\n\n\"SELECT 1\");}").unwrap().sites.pop().unwrap();
        let note=format!("// boring:reason[{number}] The schema is supplied at runtime.");
        let source=if at_call {format!("{note}\nquery(\n\nvalue)")}else{format!("\nquery(\n{note}\nvalue)")};
        let reasons=LineReasons::new(&source,std::iter::once(if at_call {1}else{3}));
        assert_eq!(site.diagnostic(Path::new(FILE),&reasons).is_none(),number==16);
    }
}
