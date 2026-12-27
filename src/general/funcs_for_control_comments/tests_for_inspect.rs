use super::*;
const SOURCE: &str = "# reject empty entries\nif x: run()";
const TOKEN: &str = "# reject empty entries";
const LINE: usize = 1;
const SITE: usize = 2;
const KIND: &str = "if";
#[test]
fn each_comment_is_consumed_once() {
    // boring:reason[26] The index accepts the physical line paired with its comment token.
    let mut scan = ControlComments::new(SOURCE, std::iter::once((LINE, TOKEN)));
    scan.inspect(SITE, KIND, None);
    scan.inspect(SITE, KIND, None);
    assert_eq!(scan.missing.len(), 1);
    // boring:reason[51] Both decisions must use the same mutable credit index.
}
proptest::proptest! {
    #[test]
    fn blank_lines_break_adjacency(gap in 1usize..12) {
        let source = format!("{TOKEN}\n{}if x: run()", "\n".repeat(gap));
        let mut scan = ControlComments::new(&source, std::iter::once((LINE,TOKEN)));
        scan.inspect(SITE+gap,KIND,None);
        assert_eq!(scan.missing.len(),1);
    }
}
