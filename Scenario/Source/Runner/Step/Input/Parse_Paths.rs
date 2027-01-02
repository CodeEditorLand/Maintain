//! # Scenario::Runner::Step::Input::Parse_Paths: Splits a comma-separated path list for Git stage/unstage.
//!
//! ## Contract
//!
//! - `Fn`: Splits a comma-separated path list for Git stage/unstage.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Input`; the parent module owns the
//!   shared contract.

/// Splits a comma-separated path list for Git stage/unstage.
pub(in crate::Runner) fn Fn(Text: &str) -> Vec<String> {
	Text.split(',')
		.map(str::trim)
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect()
}
