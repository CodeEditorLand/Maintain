//! # Scenario::Runner::Step::Truncate_Text: Bounds text to `Limit` characters.
//!
//! ## Contract
//!
//! - `Fn`: Bounds text to `Limit` characters.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step`; the parent module owns the shared
//!   contract.

/// Bounds text to `Limit` characters.
pub(in crate::Runner) fn Fn(Text: &str, Limit: usize) -> String {
	Text.chars().take(Limit).collect()
}
