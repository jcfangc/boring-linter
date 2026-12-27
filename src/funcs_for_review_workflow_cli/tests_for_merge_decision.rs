//! A rejected write must leave every serialized decision intact.
use super::{merge_decision, test_support_for_exemption::entry};
const RULE: u16 = 3;
const INVALID: &str = "wrong";
#[test]
fn wrong_pin_blocks_even_a_first_write() {
    let mut records = Default::default();
    assert!(merge_decision(&mut records, entry(RULE), Some(INVALID)).is_err());
    assert!(records.is_empty());
    // boring:reason[51] Keep the same destination through the rejected write and the no-change assertion.
}
proptest::proptest! {
    #[test]
    fn renew_exactly_one_scope(number in 1u16..60000,mode in 0..3usize){
        let mut prior=entry(number);
        prior.fingerprint="b".repeat(64);
        let mut records=vec![entry(number+1),prior];
        let before=serde_json::to_vec(&records).unwrap();
        let old_neighbor=serde_json::to_vec(&records[0]).unwrap();
        let fresh=entry(number);
        let pin=fresh.fingerprint.clone();
        let expected=[None,Some(INVALID),Some(pin.as_str())][mode];
        let result=merge_decision(&mut records,fresh,expected);
        if mode==2 {
            proptest::prop_assert!(result.unwrap());
            proptest::prop_assert_eq!(records.len(),2);
            proptest::prop_assert_eq!(serde_json::to_vec(&records[0]).unwrap(),old_neighbor);
            proptest::prop_assert_eq!(&records[1].fingerprint,&pin);
            proptest::prop_assert!(!merge_decision(&mut records,entry(number),None).unwrap());
        }else{
            proptest::prop_assert!(result.is_err());
            proptest::prop_assert_eq!(serde_json::to_vec(&records).unwrap(),before);
        }
    }
}
