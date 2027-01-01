//! # CLIEliminate::Process::Glob: the compiled file matcher
//!
//! ## Contract
//!
//! - `Fn(Pattern:&str) -> Result::Type<GlobSet>`: compile one glob pattern into
//!   a matcher.
//! - `MUST` build the matcher once per run (mechanism: `Run` calls this once
//!   before the walk).
//! - Refuses an invalid pattern (mechanism: `Result` carrying `globset::Error`
//!   as `Generator::Runtime::Error::Enum::Refused`).
//!
//! ## Limits
//!
//! - Does not walk or match files; `Collect` applies the matcher.
//! - Does not add a second pattern or negate an entry.
//!
//! Because: compiling once per run keeps the walk from parsing the pattern
//! per file, and a bad pattern is reported before any file is read.

/// Compile one pattern into a matcher.
///
/// # Errors
///
/// Returns `Err` when the pattern is not a valid glob, as reported by
/// `globset`.
pub(super) fn Fn(
	Pattern: &str,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<GlobSet> {
	let mut Builder = GlobSetBuilder::new();

	Builder.add(globset::Glob::new(Pattern).map_err(|Why| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"Glob pattern error: {Why}"
		))
	})?);

	Builder.build().map_err(|Why| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"Glob pattern error: {Why}"
		))
	})
}

use globset::{GlobSet, GlobSetBuilder};
