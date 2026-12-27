//! Machine-readable evidence is independent of terminal summaries.
use super::*;
use boring_linter::Severity;

#[test]
fn unknown_rule_cannot_be_counted_as_passing() {
    // boring:reason[24] Capture a single response to compare its warning and summary.
    let mut output = Vec::new();
    render_with_rules(&mut output, Format::Human, &[], &[u16::MAX]).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Unknown rule in boring.lock warning"));
    assert!(text.contains("Summary: 0 passed, 1 with warnings"));
    // boring:reason[51] Ownership moves to the UTF-8 decoder as soon as rendering finishes.
}
proptest::proptest! {
    #[test]
    fn json_preserves_order_locations_and_approval(lines in proptest::collection::vec(1usize..10000,1..24), cause in "(?s).{0,16}"){
        let rows:Vec<_>=lines.iter().map(|&line| Diagnostic{
            rule:"REVIEWER_REQUIREMENTS",path:Path::new("a\nb"),line,
            severity: if line%2==0 {Severity::Exempt} else {Severity::Review},
            cause:cause.clone(),remedy:"review",exemption_reason:(line%2==0).then_some("accepted at review"),
        }).collect();
        let mut bytes=Vec::new();
        render_with_rules(&mut bytes,Format::Json,&rows,&[1]).unwrap();
        let data:Vec<serde_json::Value>=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(data.len(),lines.len());
        for (record,line) in data.iter().zip(lines){
            assert_eq!(record["rule_number"],1);
            assert_eq!(record["cause"],cause);
            assert_eq!(record["evidence"]["path"],"a\nb");
            assert_eq!(record["evidence"]["line"],line);
            assert_eq!(record["impact"],if line%2==0 {"accepted"} else {"blocks_check"});
        }
    }
}
