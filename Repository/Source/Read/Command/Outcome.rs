//! # Repository::Read::Command::Outcome: turn a seam result into the one line a verb prints
//!
//! ## Contract
//!
//! - `Fn(What: &str, Done: &Runtime::Command::Output::Struct) -> String`:
//!   return `<What> ok` on exit code 0, otherwise `<What> failed (<code>)` plus
//!   the first line of stderr when non-empty.
//! - `MUST` quote at most the first line of standard error (mechanism:
//!   `lines().next()`).
//!
//! ## Limits
//!
//! - Does not quote stdout, nor more than the first line of stderr.
//! - Does not return an error for a non-zero exit; the failure is text.

/// Render one seam result as the line a repository verb prints.
pub fn Fn(
	What: &str,

	Done: &::Runtime::Command::Output::CommandOutputRow,
) -> String {
	if Done.Code == 0 {
		return format!("{} ok", What);
	}

	let First = Done.Stderr.lines().next().unwrap_or("").trim();

	if First.is_empty() {
		return format!("{} failed ({})", What, Done.Code);
	}

	format!("{} failed ({}) {}", What, Done.Code, First)
}
