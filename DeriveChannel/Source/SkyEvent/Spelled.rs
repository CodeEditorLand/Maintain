//! # DeriveChannel::SkyEvent::Spelled: the event table with the TypeScript property spelling
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<Event::ProjectEventRow>>`: the
//!   `DefineSkyEvents!` table with the TypeScript property spelling, for
//!   consumers that match a `SkyEvent.<Variant>` reference in TypeScript
//!   source.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`
//!   through `DeriveChannel::Channel::Extract::Aliases::Fn`, never from a local
//!   copy (mechanism: the one `Extract::Aliases::Fn` call in
//!   `CommonAliases::Fn`).
//! - Refuses an unreadable or unparsable source, or an empty table, as
//!   `Enum::Manifest`.

/// The event table with the TypeScript property spelling.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or the
/// table is empty.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<Vec<Event::ProjectEventRow>> {
	let Pairs = super::CommonAliases::Fn(LandRoot)?;

	let Aliases: Vec<(&str, &str)> = Pairs
		.iter()
		.map(|(Rust, TypeScript)| (Rust.as_str(), TypeScript.as_str()))
		.collect();

	let Events = super::Rows::Fn(
		LandRoot,
		super::Constants::Source::Const,
		super::Constants::Macro::Const,
		"Sky event",
	)?;

	Ok(Events
		.into_iter()
		.map(|Each| {
			Event::ProjectEventRow {
				Variant: crate::Channel::Project::Name::Fn(
					&Each.Variant,
					&Aliases,
				),

				Wire: Each.Wire,
			}
		})
		.collect())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Channel::Project::Event;
