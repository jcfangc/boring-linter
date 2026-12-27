use super::*;
#[test]
fn slice_conversion_and_explicit_traits() {
    assert!(materializing_call(&syn::parse_quote!(<[u8]>::to_vec)));
    assert!(materializing_call(&syn::parse_quote!(
        <Vec<u8> as From<_>>::from
    )));
    assert!(!materializing_call(&syn::parse_quote!(
        <Vec<u8> as project::Build>::new
    )));
}
proptest::proptest! {
    #[test]
    fn fully_qualified_owner_needs_a_standard_root(name in proptest::sample::select(&["VecDeque","HashMap","BTreeSet","BinaryHeap"][..]), custom in proptest::bool::ANY){
        let root=if custom{"other"}else{"std"};
        let path=format!("{root}::collections::{name}::new");
        assert_eq!(materializing_call(&syn::parse_str(&path).unwrap()),!custom);
    }
}
