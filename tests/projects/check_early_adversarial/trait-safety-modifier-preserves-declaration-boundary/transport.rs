pub unsafe trait Sendable {}
/// Implementors guarantee that messages can be shared across threads.
pub unsafe trait Shareable {}
