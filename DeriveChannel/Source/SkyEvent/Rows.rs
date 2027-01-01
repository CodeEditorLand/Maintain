//! # SkyEvent::Rows: read the DefineSkyEvents macro table
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Source, Macro, Kind) -> Type<Vec<Event::ProjectEventRow>>`:
//!   reads the macro table through `DeriveChannel::Channel::Extract::Fn::Fn`
//!   and refuses an empty table naming the source.
//!
//! ## Limits
//!
//! - Handles only a `Variant => "wire",` macro table.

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

	let Text =
		::Hosted::File::Read::Fn(&At).map_err(RuntimeErrorEnum::Manifest)?;

	let Events = crate::Channel::Extract::Fn::Fn(&Text, Source, Macro)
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

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Channel::Project::Event;
