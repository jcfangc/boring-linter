pub(crate) mod funcs_for_nesting;

pub(crate) mod type_intent_boundaries;
pub use type_intent_boundaries::{IntentBoundaries, has_intent_text};

pub(crate) mod funcs_for_literals;

pub(crate) mod funcs_for_source_reasons;
pub use funcs_for_source_reasons::{SourceReview, reason_number};
