//! # DeriveChannel::SkyEvent::CommonAliases: read the Common `const Aliases` pairs for the Sky event mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<(String, String)>>`: read the Common
//!   `const Aliases` pairs for the Sky event mirror through
//!   `DeriveChannel::Channel::Extract::Aliases::Fn`.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`,
//!   never from a local copy (mechanism: the one `Extract::Aliases::Fn` call).
//! - Refuses an unreadable or unparsable source, or a missing `Aliases` table,
//!   as `Enum::Manifest`.

/// Read the Common `const Aliases` pairs for the Sky event mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or has no
/// `Aliases` table.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<Vec<(String, String)>> {

	crate::Channel::Extract::Aliases::Fn(
		&::Hosted::File::Read::Fn(
			&LandRoot.join(super::Constants::Source::Const),
		)
		.map_err(RuntimeErrorEnum::Manifest)?,

		super::Constants::Source::Const,

		"Aliases",
	)
	.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))
}

use std::path::Path;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};
