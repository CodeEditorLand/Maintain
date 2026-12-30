//! # CodegenSync::Sync::Vocabulary::Define::Fn: render the build-time define mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: read the
//!   `Common::Runtime::Build::Define::Table::Const` constant through
//!   `Derive::Define::Extract::Fn::Fn`, render `Defines.ts` (the table plus
//!   `ResolveDefines`) and return its path and text.
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` refuse an empty table naming the source path (mechanism: empty
//!   check mapped to `Enum::Manifest`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate `Kind` against the closed union `Dev | Build | Env`
//!   beyond the TypeScript alias it emits.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the build-time define mirror (table + resolver) as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::super::super::Artefact::Struct> {
	let At = LandRoot.join(::DeriveChannel::SkyEvent::Constants::Source::Const);

	let Text = super::super::super::Read::Fn(&At)?;

	let Rows = ::Derive::Define::Extract::Fn::Fn(
		&Text,
		::DeriveChannel::SkyEvent::Constants::Source::Const,
	)
	.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	if Rows.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no define rows found",
			At.display()
		)));
	}

	Ok(super::super::super::Artefact::Struct {
		Path:LandRoot.join(super::Constants::Destination::Const),
		Text:super::Render::Fn(&Rows)?,
	})
}

use std::path::Path;

use ::Derive::Define::Project::Row;
use ::Generator::Runtime::Error::{Enum, Result::Type};
