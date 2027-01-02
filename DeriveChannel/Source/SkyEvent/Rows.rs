//! # SkyEvent::Rows: read the canonical Descriptor SkyEvent rows
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Source, Macro, Kind) -> Type<Vec<Event::ProjectEventRow>>`:
//!   reads the variant/wire rows from `Common::IPC::Descriptor::Table::Events()`
//!   (the one canonical owner) and refuses an empty table naming the source.
//!
//! ## Limits
//!
//! - Keeps the legacy `(Source, Macro, Kind)` parameters for call-site
//!   compatibility; no carrier text is read.

/// Read the Descriptor SkyEvent rows and refuse an empty result naming the source.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the Descriptor event table is empty.
pub fn Fn(
	_LandRoot: &Path,

	Source: &str,

	_Macro: &str,

	Kind: &str,
) -> ErrorResultType<Vec<Event::ProjectEventRow>> {
	let Events: Vec<Event::ProjectEventRow> =
		Common::IPC::Descriptor::Table::Events()
			.into_iter()
			.map(|Each| Event::ProjectEventRow {
				Variant: Each.Variant.to_string(),

				Wire: Each.Wire.to_string(),
			})
			.collect();

	if Events.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"{Source}: no {Kind} rows found"
		)));
	}

	Ok(Events)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Channel::Project::Event;
