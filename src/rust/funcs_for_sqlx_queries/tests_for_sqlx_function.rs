//! Qualified builders must select an inherent method on the SQLx type.
use super::{RuntimeApi, sqlx_function};
#[test]
fn trait_qualification_is_not_an_inherent_constructor() {
    assert!(sqlx_function(&syn::parse_quote!(<sqlx::QueryBuilder<Db> as Factory>::new)).is_none());
}
proptest::proptest! {
    #[test]
    fn constructor_requires_correct_crate_and_method(root in "sqlx|other",method in "new|with_arguments|push",qualified in proptest::bool::ANY) {
        let path=if qualified {format!("<{root}::QueryBuilder<Db>>::{method}")}else{format!("{root}::QueryBuilder::<Db>::{method}")};
        let call=sqlx_function(&syn::parse_str(&path).unwrap());
        assert_eq!(call.is_some(),root=="sqlx" && method!="push");
        if let Some(call)=call {assert_eq!(call.api,RuntimeApi::Builder);}
    }
}
