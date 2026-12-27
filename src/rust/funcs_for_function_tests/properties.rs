//! Recognize the named test form of proptest without expanding arbitrary macros.
use super::{active, test_attribute};
use syn::{Attribute, Ident, Token, braced, parenthesized, parse::ParseStream};

pub(super) fn property_test(item: &syn::ItemMacro) -> bool {
    let path = &item.mac.path;
    let names: Vec<_> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    // Accept an imported macro or its usual crate-qualified spelling.
    if !(names == ["proptest"] || names == ["proptest", "proptest"]) || !active(&item.attrs) {
        return false;
    }
    item.mac.parse_body_with(declarations).unwrap_or(false)
}

fn declarations(input: ParseStream<'_>) -> syn::Result<bool> {
    let config = input.call(Attribute::parse_inner)?;
    let mut found = false;
    // Multiple named properties can follow an optional proptest_config attribute.
    while !input.is_empty() {
        let attrs = input.call(Attribute::parse_outer)?;
        input.parse::<Token![fn]>()?;
        input.parse::<Ident>()?;
        let args;
        parenthesized!(args in input);
        let tokens = args.parse::<proc_macro2::TokenStream>()?;
        let body;
        braced!(body in input);
        body.parse::<proc_macro2::TokenStream>()?;
        found |= !tokens.is_empty() && active(&attrs) && attrs.iter().any(test_attribute);
    }
    Ok(found && active(&config))
}
