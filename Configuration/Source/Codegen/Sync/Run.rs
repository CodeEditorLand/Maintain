//! # Codegen::Sync::Run: the one entry point for the nine Sync artefacts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render every artefact
//!   from its derived facts, compare the bytes on disk, write them unless
//!   `DryRun`, print one line per artefact and the channel warnings, and return
//!   whether any artefact changed.
//! - `MUST` render every artefact before the first write, so a failure in one
//!   generator leaves the tree untouched (mechanism: all `Plan` calls precede
//!   `Table::Write`).
//! - `MUST` keep the printed class order `sync-handlers`, `sync-channels`,
//!   `sync-sky-events`, `sync-channel-mirror`, `sync-channel-event`,
//!   `sync-channel-route`, `sync-defines`, `sync-channel-stub`,
//!   `sync-discard-vocabulary` (mechanism: the `Show::Fn` order).
//! - `MUST` print the channel warnings after the artefact lines (mechanism:
//!   `SkyChannel::Warn` after the `Show::Fn` calls).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `match DryRun`).
//!
//! ## Limits
//!
//! - Does not choose or validate a destination path; each artefact child owns
//!   the path it returns.
//! - Does not verify the generated TypeScript compiles; each renderer calls
//!   `Table::Validate` on its own text.
//!
//! Because: one orchestrator owns the dry-run and write decision and the
//! producer stamp, so every artefact is compared and written the same way.

use std::path::Path;

use crate::{
	Codegen::{Emit, Show, Table},
	Runtime::Error::Result::Type,
};

use super::{
	Artefact,
	Channel,
	ChannelEvent,
	Define,
	Discard,
	Handler,
	Route,
	SkyChannel,
	SkyEvent,
	Stub,
};

/// The provenance producer stamped on every file this generator writes.
const Producer:&str = "Maintain Codegen Sync";

/// Render every artefact, compare, write unless `DryRun`, and report.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source tree cannot be read, a scan yields
/// no rows where the source requires them, or a generated file cannot be
/// rendered, validated or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {

	let HandlerPlan = Handler::Fn(LandRoot)?;

	let SkyChannelOutput = SkyChannel::Fn(LandRoot)?;

	let SkyEventPlan = SkyEvent::Fn(LandRoot)?;

	let ChannelPlan = Channel::Fn(LandRoot)?;

	let ChannelEventPlan =
		ChannelEvent::Fn(LandRoot, &SkyChannelOutput.Channels)?;

	let RoutePlan = Route::Fn(LandRoot)?;

	let DefinePlan = Define::Fn(LandRoot)?;

	let DiscardPlan = Discard::Fn(LandRoot)?;

	let StubPlan = Stub::Fn(LandRoot)?;

	let HandlerEmit = Changed(&HandlerPlan)?;

	let SkyChannelEmit = Changed(&SkyChannelOutput.Plan)?;

	let SkyEventEmit = Changed(&SkyEventPlan)?;

	let ChannelEmit = Changed(&ChannelPlan)?;

	let ChannelEventEmit = Changed(&ChannelEventPlan)?;

	let RouteEmit = Changed(&RoutePlan)?;

	let DefineEmit = Changed(&DefinePlan)?;

	let DiscardEmit = Changed(&DiscardPlan)?;

	let StubEmit = Changed(&StubPlan)?;

	match DryRun {
		true => {},

		false => {
			Write(&HandlerPlan)?;

			Write(&SkyChannelOutput.Plan)?;

			Write(&SkyEventPlan)?;

			Write(&ChannelPlan)?;

			Write(&ChannelEventPlan)?;

			Write(&RoutePlan)?;

			Write(&DefinePlan)?;

			Write(&DiscardPlan)?;

			Write(&StubPlan)?;
		},
	}

	let HandlerChanged = Show::Fn("sync-handlers", &[HandlerEmit]);

	let ChannelChanged = Show::Fn("sync-channels", &[SkyChannelEmit]);

	let SkyEventChanged = Show::Fn("sync-sky-events", &[SkyEventEmit]);

	let ChannelMirrorChanged = Show::Fn("sync-channel-mirror", &[ChannelEmit]);

	let ChannelEventChanged =
		Show::Fn("sync-channel-event", &[ChannelEventEmit]);

	let RouteChanged = Show::Fn("sync-channel-route", &[RouteEmit]);

	let DefineChanged = Show::Fn("sync-defines", &[DefineEmit]);

	let StubChanged = Show::Fn("sync-channel-stub", &[StubEmit]);

	let DiscardChanged = Show::Fn("sync-discard-vocabulary", &[DiscardEmit]);

	SkyChannel::Warn(&SkyChannelOutput.Channels);

	Ok(HandlerChanged
		|| ChannelChanged
		|| SkyEventChanged
		|| ChannelMirrorChanged
		|| ChannelEventChanged
		|| RouteChanged
		|| DefineChanged
		|| StubChanged
		|| DiscardChanged)
}

/// Compare one rendered artefact against the bytes on disk.
fn Changed(Plan:&Artefact) -> Type<Emit::Struct> {

	Ok(Emit::Struct {
		Changed:Table::Differs(&Plan.Path, Plan.Text.as_bytes(), Producer)?,

		Path:Plan.Path.clone(),
	})
}

/// Write one rendered artefact.
fn Write(Plan:&Artefact) -> Type<()> {

	Table::Write(&Plan.Path, &Plan.Text, Producer).map(|_| ())
}
