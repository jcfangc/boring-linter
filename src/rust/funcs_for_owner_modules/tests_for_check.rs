//! Reporting is limited to selected files, including unresolved declarations.
use super::test_support_for_crate_modules::*;
use super::*;
const ROOT: &str = "/workspace";
const PATH: &str = "lib.rs";
const BAD: &str = "tests";
const BASE: usize = 0;

#[test]
fn excluded_parent_supplies_no_module_findings() {
    let mut graph = tree();
    append(&mut graph, BASE, BAD);
    assert!(graph.check(Path::new(ROOT), &[], None).is_empty());
    assert_eq!(
        graph.check(Path::new(ROOT), &[Path::new(PATH)], None).len(),
        1
    );
    // boring:reason[51] Compare both selections against the same populated tree.
}

proptest::proptest! {
    #[test]
    fn unresolved_sites_retain_the_parent_line(
        line in 1usize..2000,
        selected in proptest::bool::ANY,
    ) {
        let mut graph = tree();
        graph.unresolved.push(Unresolved {
            path: Path::new(ROOT).join(PATH),
            line,
            name: "tests_for_missing".into(),
        });
        let selector = if selected { PATH } else { "other.rs" };
        let findings = graph.check(Path::new(ROOT), &[Path::new(selector)], None);
        assert_eq!(findings.first().map(|f| f.line), selected.then_some(line));
    }
}
