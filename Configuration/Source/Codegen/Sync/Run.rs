//! # Codegen::Sync::Run: the one entry point for the nine Sync artefacts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render every artefact
//!   from its derived facts, hand each one to `Codegen::Emit::Write` (which
//!   compares and writes unless `DryRun`), print one line per artefact and the
//!   channel warnings, and return whether any artefact changed.
//! - `MUST` render every artefact before the first write, so a failure in one
//!   generator leaves the tree untouched (mechanism: all `Plan` calls precede
//!   `Emit::Write`).
//! - `MUST` keep the printed class order `sync-handlers`, `sync-channels`,
//!   `sync-sky-events`, `sync-channel-mirror`, `sync-channel-event`,
//!   `sync-channel-route`, `sync-defines`, `sync-channel-stub`,
//!   `sync-discard-vocabulary` (mechanism: the `Show::Fn` order).
//! - `MUST` print the channel warnings after the artefact lines (mechanism:
//!   `SkyChannel::Warn` after the `Show::Fn` calls).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//!
//! ## Limits
//!
//! - Does not choose or validate a destination path; each artefact child owns
//!   the path it returns.
//! - Does not verify the generated TypeScript compiles itself; each renderer
//!   calls `Table::Validate` on its own text and `Emit::Write` runs the shared
//!   Eliminate write stage.
//!
//! Because: one orchestrator owns the dry-run and write decision and the
//! producer stamp, so every artefact is compared and written the same way.

use std::path::Path;

use crate::{
	Codegen::{Emit, Show},
	Runtime::Error::Result::Type,
};
use super::{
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

	let HandlerEmit = Emit::Write(
		&HandlerPlan.Path,
		&HandlerPlan.Text,
		Producer,
		DryRun,
		None,
	)?;

	let SkyChannelEmit = Emit::Write(
		&SkyChannelOutput.Plan.Path,
		&SkyChannelOutput.Plan.Text,
		Producer,
		DryRun,
		None,
	)?;

	let SkyEventEmit = Emit::Write(
		&SkyEventPlan.Path,
		&SkyEventPlan.Text,
		Producer,
		DryRun,
		None,
	)?;

	let ChannelEmit = Emit::Write(
		&ChannelPlan.Path,
		&ChannelPlan.Text,
		Producer,
		DryRun,
		None,
	)?;

	let ChannelEventEmit = Emit::Write(
		&ChannelEventPlan.Path,
		&ChannelEventPlan.Text,
		Producer,
		DryRun,
		None,
	)?;

	let RouteEmit =
		Emit::Write(&RoutePlan.Path, &RoutePlan.Text, Producer, DryRun, None)?;

	let DefineEmit = Emit::Write(
		&DefinePlan.Path,
		&DefinePlan.Text,
		Producer,
		DryRun,
		None,
	)?;

	let DiscardEmit = Emit::Write(
		&DiscardPlan.Path,
		&DiscardPlan.Text,
		Producer,
		DryRun,
		None,
	)?;

	let StubEmit =
		Emit::Write(&StubPlan.Path, &StubPlan.Text, Producer, DryRun, None)?;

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
