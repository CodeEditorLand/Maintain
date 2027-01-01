//! # DocumentationCore::Active: the rustdoc version line a pass compares against
//!
//! ## Contract
//!
//! - `Fn() -> Type<String>`: the active rustdoc version line with the leading
//!   `rustdoc ` removed and surrounding whitespace trimmed.
//! - `MUST` refuse an absent or empty toolchain version as
//!   `Enum::Refused("rustdoc: not on the search path")`, so a stale tree is
//!   never matched against every page.
//!
//! ## Limits
//!
//! - Reads the toolchain once per call; no toolchain selection.

/// The active rustdoc version line.
pub fn Fn() -> ErrorResultType<String> {

	let Line = Hosted::Environment::Toolchain::Resolve::Version_Line(
		Hosted::Environment::Toolchain::Tool::Tool::Rustdoc,
	)
	.unwrap_or_default();

	let Active = Line.trim_start_matches("rustdoc ").trim().to_string();

	match Active.is_empty() {
		true => {
			Err(RuntimeErrorEnum::Refused(
				"rustdoc: not on the search path".to_string(),
			))
		},

		false => Ok(Active),
	}
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
