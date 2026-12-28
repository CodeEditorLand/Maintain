//! # Derive::Transport::Project::Name::LastSegment: The last `:` or `.` segment of a normalised name.
//!
//! ## Contract
//!
//! - `Fn`: the last `:` or `.` segment of a normalised name.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Project::Name`; the parent module owns the
//!   shared contract.

/// The last `:` or `.` segment of a normalised name.
pub(crate) fn Fn(Value:&str) -> &str {

	Value.rsplit([':', '.']).next().unwrap_or(Value)
}
