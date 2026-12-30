//! # CodegenSync::Sync::Registry::Stub::Fn: render the channel stub mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: read the
//!   `ChannelStub::Table::Const` constant through
//!   `DeriveChannel::Stub::Extract::Fn::Fn`, render `ChannelStubMap.ts` (rows plus the
//!   sentinel hydrator) and return its path and text.
//! - `MUST` accept an empty table: every channel served by a Mountain handler
//!   is the burn-down goal (mechanism: no empty check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate that a row's `Methods` text is a JSON object; it is
//!   carried as a TypeScript `Value::Raw` expression and the consumer hydrator
//!   owns the sentinel semantics.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the channel stub mirror (rows + sentinel-hydrating loader).
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, or when
/// the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::super::super::Artefact::Struct> {
	let At = LandRoot.join(::DeriveChannel::SkyEvent::Constants::Source::Const);

	let Text = super::super::super::Read::Fn(&At)?;

	let Rows = ::DeriveChannel::Stub::Extract::Fn::Fn(
		&Text,
		::DeriveChannel::SkyEvent::Constants::Source::Const,
	)
	.map_err(|Each| {
		::Generator::Runtime::Error::Enum::Manifest(Each.join("; "))
	})?;

	Ok(super::super::super::Artefact::Struct {
		Path:LandRoot.join(super::Constants::Destination::Const),
		Text:super::Render::Fn(&Rows)?,
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
