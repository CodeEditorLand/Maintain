//! # Codegen::Sync::Registry::SkyEvent::CommonAliases: read the Common `const Aliases` pairs for the Sky event mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<(String, String)>>`: read the Common
//!   `const Aliases` pairs for the Sky event mirror through
//!   `Derive::Channel::Extract::Aliases::Fn`.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`,
//!   never from a local copy (mechanism: the one `Extract::Aliases::Fn` call).
//! - Refuses an unreadable or unparsable source, or a missing `Aliases` table,
//!   as `Enum::Manifest`.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

/// Read the Common `const Aliases` pairs for the Sky event mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or has no
/// `Aliases` table.
pub fn Fn(LandRoot:&Path) -> Type<Vec<(String, String)>> {
	let Text = super::super::super::Read::Fn(
		&LandRoot.join(super::Constants::Source::Const),
	)?;

	crate::Derive::Channel::Extract::Aliases::Fn(
		&Text,
		super::Constants::Source::Const,
		"Aliases",
	)
		.map_err(|Each| Enum::Manifest(Each.join("; ")))
}
