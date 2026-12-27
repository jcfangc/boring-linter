use super::*;
const FILE: &str = "body.rs";
const NODE: &str = "\n\nx";
#[test]
fn uses_the_node_start_line() {
    let expr = syn::parse_str::<Expr>(NODE).unwrap();
    let mut scan = Scan {
        path: Path::new(FILE),
        mode: SourceReview::Tuples,
        in_loop: false,
        findings: Default::default(),
    };
    scan.report(&expr, TUPLE);
    assert_eq!(scan.findings[0].line, 3);
    // boring:reason[51] Capture the finding from a single visit before inspecting its location.
}
proptest::proptest! {
    #[test]
    fn shifts_with_leading_lines(n in 0..48usize){
        let expr=syn::parse_str::<Expr>(&("\n".repeat(n)+"x")).unwrap();
        let mut scan=Scan{path:Path::new(FILE),mode:SourceReview::Tuples,in_loop:false,findings:vec![]};
        scan.report(&expr,TUPLE);
        assert_eq!(scan.findings[0].line,n+1);
        assert_eq!(scan.findings[0].rule,TUPLE);
    }
}
