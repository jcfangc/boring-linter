//! Status, JSON shape and syntax errors are independent verification requirements.
use super::decode;
const SYNTAX:&[u8]=br#"[{"filename":"bad.py","code":"invalid-syntax","message":"bad token","location":{"row":7}}]"#;
#[test]
fn syntax_failure_names_the_input_and_line() {
    assert!(matches!(decode(SYNTAX,false),Err(e) if e.to_string().contains("bad.py:7: bad token")));
}
proptest::proptest! {
    #[test]
    fn accepts_only_consistent_status_and_one_based_positions(clean in proptest::bool::ANY,count in 0..6usize,row in 0..5usize){
        let payload=vec![serde_json::json!({"filename":"a.py","code":"ANN401","message":"dynamic","location":{"row":row}});count];
        let result=decode(&serde_json::to_vec(&payload).unwrap(),clean);
        assert_eq!(result.is_ok(),(clean==(count==0)) && (count==0 || row>0));
    }
}
