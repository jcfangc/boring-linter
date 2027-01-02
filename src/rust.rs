mod funcs_for_cargo_metadata;
mod funcs_for_function_tests;
pub use funcs_for_function_tests::check_function_tests;
mod funcs_for_database_tests;
pub use funcs_for_database_tests::{DATABASE_TEST_RULES, DatabaseTestReview, check_database_tests};
mod funcs_for_crate_layout;

pub use funcs_for_crate_layout::{DomainWrapper, domain_wrappers};

mod funcs_for_sqlx_queries;

pub use funcs_for_sqlx_queries::{
    RUNTIME_QUERY_REQUIREMENT, STATIC_QUERY_REQUIREMENT, SqlxFileReference, SqlxSources,
    UNCHECKED_QUERY_REQUIREMENT, review_sqlx_queries, review_static_runtime_queries, sqlx_literals,
    sqlx_sources,
};

mod funcs_for_module_paths;
pub use funcs_for_module_paths::{MODULE_PATH_REQUIREMENT, MODULE_PATH_RULE, check_module_paths};

mod funcs_for_layout;
pub use funcs_for_layout::{
    check_owner_layout, check_test_modules, check_type_layout, is_type_owner,
};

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

mod funcs_for_line_comments;
pub use funcs_for_line_comments::line_comments;

mod funcs_for_analyzer;
mod funcs_for_owner_modules;
pub use funcs_for_owner_modules::{
    OWNER_MODULE_DIAGNOSTIC, OwnerModuleFinding, check_owner_modules,
};

mod funcs_for_shared_items;
mod funcs_for_workspace_roles;
pub use funcs_for_workspace_roles::check_workspace_roles;

mod funcs_for_mutable_scopes;
pub use funcs_for_mutable_scopes::review_mutable_scopes;

mod funcs_for_thin_wrappers;
pub use funcs_for_thin_wrappers::review_thin_wrappers;
mod funcs_for_forwarding;
pub use funcs_for_forwarding::FORWARDING_REQUIREMENT;
mod funcs_for_single_field_structs;
pub use funcs_for_single_field_structs::WRAPPER_REQUIREMENT;

mod funcs_for_field_access;
pub use funcs_for_field_access::review_field_access;

mod funcs_for_cargo_project;
pub use funcs_for_cargo_project::can_check_owner_modules;

// Check the intent of individual control-flow decisions independently of layout.
mod funcs_for_control_comments;
pub use funcs_for_control_comments::check_control_comments;

mod funcs_for_effective_lines;
pub use funcs_for_effective_lines::review_effective_lines;
