//! theme: python
//! Expose Python checks that share RustPython offsets and newline conventions.
pub(crate) mod source_lines;

mod funcs_for_nesting;
pub use funcs_for_nesting::check_nesting;

mod funcs_for_named_results;
pub use funcs_for_named_results::check_result_tuples;

mod funcs_for_string_matches;
pub use funcs_for_string_matches::review_string_matches;

mod funcs_for_intent_comments;
pub use funcs_for_intent_comments::check_intent_comments;

mod funcs_for_literals;
pub use funcs_for_literals::review_literals;

mod funcs_for_source_reasons;
pub use funcs_for_source_reasons::review_source;

mod funcs_for_variable_annotations;
pub use funcs_for_variable_annotations::review_variable_annotations;

// Check the intent of individual control-flow decisions independently of layout.
mod funcs_for_control_comments;
pub use funcs_for_control_comments::check_control_comments;

mod funcs_for_type_ignores;
pub use funcs_for_type_ignores::review_type_ignores;

mod funcs_for_effective_lines;
pub use funcs_for_effective_lines::review_effective_lines;
