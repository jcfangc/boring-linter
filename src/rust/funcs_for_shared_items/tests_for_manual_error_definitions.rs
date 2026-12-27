//! Resolve the trait before accepting an implementation's target as a shared error.
use super::test_support_for_check_shared_items::*;
use super::*;

const URI: &str = "file:///project/lib.rs";
const IMPL: &str = "impl local::Error for Failure {}";
const NONSTANDARD: &str = "file:///other.rs";
const ZERO: u64 = 0;

#[test]
fn similarly_named_trait_does_not_request_the_target() {
    let files = document_index(URI, IMPL);
    let response = target(NONSTANDARD, ZERO, ZERO);
    assert!(
        manual_error_definitions(&files, &mut scripted([response]))
            .unwrap()
            .is_empty()
    );
}

proptest::proptest! {
    #[test]
    fn fallback_uses_target_definition_only_when_type_lookup_is_empty(
        line in 1u64..500,
        direct in proptest::bool::ANY,
    ) {
        let files = Files::from([(URI.into(), source("impl std::error::Error for Failure {}"))]);
        let trait_location = target("file:///library/std/src/error.rs", 0, 0);
        let type_location = if direct {
            target(URI, line, 0)
        } else {
            serde_json::Value::Null
        };
        let fallback = target(URI, line + 1, 0);
        let errors = manual_error_definitions(
            &files,
            &mut scripted([trait_location, type_location, fallback]),
        )
        .unwrap();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors.first().unwrap().position.line,
            if direct { line } else { line + 1 }
        );
    }
}
