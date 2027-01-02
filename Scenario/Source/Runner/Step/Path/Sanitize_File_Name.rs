//! # Scenario::Runner::Step::Path::Sanitize_File_Name: Sanitizes one log file name component.
//!
//! ## Contract
//!
//! - `Fn`: Sanitizes one log file name component.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Path`; the parent module owns the
//!   shared contract.

/// Sanitizes one log file name component.
pub(in crate::Runner) fn Fn(Text: &str) -> String {
	let Clean: String = Text
		.chars()
		.map(|Character| {
			if Character.is_ascii_alphanumeric()
				|| Character == '-'
				|| Character == '_'
			{
				Character
			} else {
				'-'
			}
		})
		.collect();

	if Clean.is_empty() { String::from("scenario") } else { Clean }
}
