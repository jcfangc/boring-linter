mod funcs_for_database_operations;

pub use funcs_for_database_operations::{DatabaseConfig, check_operation};

mod funcs_for_jsonc;
mod funcs_for_rust_analyzer;

pub use funcs_for_rust_analyzer::check_rust_analyzer;

mod funcs_for_migration_history;
pub use funcs_for_migration_history::check_migrations;

mod funcs_for_cargo_metadata;
mod funcs_for_doc_policy;
pub use funcs_for_doc_policy::manifests_missing_docs;
mod funcs_for_crate_layout;
mod funcs_for_property_tests;
mod funcs_for_workspace_roles;

pub use funcs_for_crate_layout::{DomainWrapper, domain_wrappers};
pub use funcs_for_property_tests::has_proptest_dependency;
pub use funcs_for_workspace_roles::{RoleDependency, WorkspaceRole, check_workspace_roles};

mod funcs_for_sqlx_metadata;
mod funcs_for_sqlx_queries;

pub use funcs_for_sqlx_metadata::{check_sqlx_metadata, sqlx_workspace_root};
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
