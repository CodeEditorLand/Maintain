//! # Scenario::Runner::Step::Input::Split_Arguments: Splits a whitespace-separated argument string.
//!
//! ## Contract
//!
//! - `Fn`: Splits a whitespace-separated argument string.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Input`; the parent module owns the
//!   shared contract.

/// Splits a whitespace-separated argument string.
pub(in crate::Runner) fn Fn(Text: &str) -> Vec<String> {
	Text.split_whitespace().map(str::to_string).collect()
}
