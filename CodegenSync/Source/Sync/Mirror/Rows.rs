//! # CodegenSync::Sync::Mirror::Rows: read one macro table
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Source>, <Macro>, <Kind>) -> Type<Vec<Event::Struct>>`:
//!   reads the macro table through `DeriveChannel::Channel::Extract::Fn::Fn`
//!   and refuses an empty table naming the source.
//! - Refuses an unreadable or unparsable source, or an empty table, as
//!   `Enum::Manifest` (mechanism: `Result`).
//! - `MUST` read the table through the syntax-aware extractor, never a regex
//!   over the file text (mechanism: the one
//!   `DeriveChannel::Channel::Extract::Fn::Fn` call).
//!
//! ## Limits
//!
//! - Handles only a `Variant => "wire",` macro table.
//! - Does not validate wire uniqueness.

/// Read one macro table and refuse an empty result naming the source.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or the
/// table is empty.
pub fn Fn(
	LandRoot: &Path,

	Source: &str,

	Macro: &str,

	Kind: &str,
) -> ErrorResultType<Vec<Event::ProjectEventRow>> {
	let At = LandRoot.join(Source);

	let Text = super::super::Read::Fn(&At)?;

	let Events =
		::DeriveChannel::Channel::Extract::Fn::Fn(&Text, Source, Macro)
			.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))?;

	if Events.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"{}: no {} rows found",
			At.display(),
			Kind
		)));
	}

	Ok(Events)
}

use std::path::Path;

use ::DeriveChannel::Channel::Project::Event;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
