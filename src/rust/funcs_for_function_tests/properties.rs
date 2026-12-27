//! Recognize the named test form of proptest without expanding arbitrary macros.
use super::{active, test_attribute};
use syn::{Attribute, Ident, Token, braced, parenthesized, parse::ParseStream};

const PROPTEST: &str = "proptest";
const QUALIFIED_DEPTH: usize = 2;

pub(super) fn property_test(item: &syn::ItemMacro) -> bool {
    let invocation = &item.mac;
    let path = &invocation.path;
    // Accept the imported name or one explicit proptest crate qualifier.
    if path.segments.is_empty()
        || path.segments.len() > QUALIFIED_DEPTH
        || !path
            .segments
            .iter()
            .all(|segment| segment.ident == PROPTEST)
        || !active(&item.attrs)
    {
        // Disabled and unrelated macros cannot supply runnable properties.
        return false;
    }
    item.mac.parse_body_with(declarations).unwrap_or(false)
}

fn declarations(
    // boring:reason[50] ParseStream is syn’s shared ParseBuffer reference.
    input: ParseStream<'_>,
) -> syn::Result<bool> {
    let config = input.call(Attribute::parse_inner)?;
    let mut found = false;
    // Multiple named properties can follow an optional proptest_config attribute.
    while !input.is_empty() {
        // Parse every declaration so malformed trailing tokens invalidate the invocation.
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
    // boring:reason[51] A valid property can occur anywhere, but the parser must consume the entire macro before accepting it.
}

#[cfg(test)]
mod tests_for_declarations;

#[cfg(test)]
mod tests_for_property_test;
