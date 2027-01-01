//! # CodegenSync::Sync::Registry::ChannelEvent::Fn: render the channel-event bridge rows as TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Emitted:&[Channel::Struct]) ->
//!   Type<Artefact::SyncArtefact>`: render
//!   `Element/Wind/Source/IPC/Generated/ChannelEvent.ts` from `Rows`.
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).

/// Render the channel-event bridge rows as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived or the rendered
/// TypeScript does not parse.
pub fn Fn(
	LandRoot: &Path,

	Emitted: &[ChannelRow::ProjectChannelRow],
) -> ErrorResultType<super::super::super::Artefact::SyncArtefact> {
	let Rows = super::Rows::Fn(LandRoot, Emitted)?;

	Ok(super::super::super::Artefact::SyncArtefact {
		Path: LandRoot.join(super::Constants::Destination::Const),
		Text: super::Render::Fn(&Rows)?,
	})
}

use std::path::Path;

use ::DeriveSkyChannel::SkyChannel::Project::Channel as ChannelRow;
use ::Generator::Runtime::Error::Result::ErrorResultType;
