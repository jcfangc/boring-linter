use fingerprints::{Rule, SourceSpec};

macro_rules! source_check {
    (group: $group:literal, applicability: $language:ident, by_default: $default:literal,
     rust: $rust:expr, python: $python:expr $(,)?) => {
        Some(super::SourceSpec {
            group: $group,
            applicability: stringify!($language),
            by_default: $default,
            rust: stringify!($rust),
            python: stringify!($python),
        })
    };
}

macro_rules! rule {
    (number: $number:literal, code: $code:literal, title: $title:literal,
     requirements: $requirements:literal, policy: $policy:ident,
     sources: [$($source:literal,)*], source_check: $check:expr $(, init: $init:path)? $(,)?) => {
        super::Rule {
            number: $number,
            code: $code,
            title: $title,
            requirements: $requirements,
            policy: stringify!($policy),
            sources: &[$($source,)*],
            source_check: $check,
            init: stringify!($($init)?),
        }
    };
}

mod catalog {
    use super::{Rule, SourceSpec};
    include!("../src/rules/catalog.rs");
}
