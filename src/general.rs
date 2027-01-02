pub(crate) mod funcs_for_nesting;

pub(crate) mod type_intent_boundaries;
pub use type_intent_boundaries::{IntentBoundaries, has_intent_text};

pub(crate) mod funcs_for_literals;

mod type_line_reasons;
pub use type_line_reasons::LineReasons;

pub(crate) mod funcs_for_source_reasons;
pub use funcs_for_source_reasons::SourceReview;

mod funcs_for_reason_number;
pub use funcs_for_reason_number::reason_number;

// Check the intent of individual control-flow decisions independently of layout.
pub(crate) mod funcs_for_control_comments;

pub(crate) mod funcs_for_comment_intent;

pub(crate) mod funcs_for_effective_lines;
