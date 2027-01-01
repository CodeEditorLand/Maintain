//! # Console::Route: Classify one Console line and print the command's answer.
//!
//! ## Contract
//!
//! - `Fn`: Classify one Console line and print the command's answer.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Classify one Console line and print the command's answer.
///
/// `Watched` is the number of `Change` rows the `watch` command has already
/// printed; the command advances it.
///
/// # Errors
///
/// Returns `Err` when the dispatched store read or write fails.
pub(crate) fn Fn(
	Path: &std::path::Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	crate::Console::Dispatch::Fn(Path, Words, Watched)
}
