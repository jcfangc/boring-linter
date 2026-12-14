mod funcs_for_cargo_metadata;
mod funcs_for_crate_layout;

pub use funcs_for_crate_layout::{DomainWrapper, domain_wrappers};

mod funcs_for_sqlx_queries;

pub use funcs_for_sqlx_queries::review_static_runtime_queries;

mod funcs_for_layout;
pub use funcs_for_layout::{check_type_layout, is_type_owner};

mod funcs_for_nesting;
pub use funcs_for_nesting::check_nesting;

mod funcs_for_named_results;
pub use funcs_for_named_results::check_result_tuples;

mod funcs_for_string_matches;
pub use funcs_for_string_matches::review_string_matches;

mod funcs_for_type_erasure;
pub use funcs_for_type_erasure::check_any_types;

mod funcs_for_intent_comments;
pub use funcs_for_intent_comments::check_intent_comments;

mod funcs_for_literals;
pub use funcs_for_literals::review_literals;

mod funcs_for_source_reasons;
pub use funcs_for_source_reasons::review_source;
