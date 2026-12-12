mod funcs_for_intent_comments;

pub use funcs_for_intent_comments::check_intent_comments;

mod funcs_for_type_ignores;
pub use funcs_for_type_ignores::check_type_ignores;

mod funcs_for_nesting;
pub use funcs_for_nesting::check_nesting;

mod funcs_for_named_results;
pub use funcs_for_named_results::check_result_tuples;

mod funcs_for_string_matches;
pub use funcs_for_string_matches::review_string_matches;
