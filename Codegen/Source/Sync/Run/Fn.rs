//! # Codegen::Sync::Run::Fn: the one entry point for the nine Sync artefacts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render every artefact
//!   from its derived facts, hand each one to `Generator::Codegen::Engine::Emit::Write`
//!   (which compares and writes unless `DryRun`), print one line per output file
//!   and the channel warnings, and return whether any output changed. The
//!   channel mirror artefact owns three output files (`Channel.ts`,
//!   `Channel.Constants.ts` and `Channel.Table.ts`) printed under the one
//!   `sync-channel-mirror` class.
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
//! - Does not verify the generated TypeScript compiles itself; the shared
//!   `Emit::Write` write stage gates each changed `.ts` output once at its real
//!   path.

/// Render every artefact, compare, write unless `DryRun`, and report.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source tree cannot be read, a scan yields
/// no rows where the source requires them, or a generated file cannot be
/// rendered, validated or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let HandlerPlan = Handler::Fn::Fn(LandRoot)?;

	let SkyChannelOutput = SkyChannel::Fn::Fn(LandRoot)?;

	let SkyEventPlan = SkyEvent::Fn::Fn(LandRoot)?;

	let ChannelPlan = Channel::Fn::Fn(LandRoot)?;

	let ChannelEventPlan =
		ChannelEvent::Fn::Fn(LandRoot, &SkyChannelOutput.Channels)?;

	let RoutePlan = Route::Fn::Fn(LandRoot)?;

	let DefinePlan = Define::Fn::Fn(LandRoot)?;

	let DiscardPlan = Discard::Fn::Fn(LandRoot)?;

	let StubPlan = Stub::Fn::Fn(LandRoot)?;

	let HandlerEmit = Emit::Write::Bytes::Fn(
		&HandlerPlan.Path,
		HandlerPlan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let SkyChannelEmit = Emit::Write::Bytes::Fn(
		&SkyChannelOutput.Plan.Path,
		SkyChannelOutput.Plan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let SkyEventEmit = Emit::Write::Bytes::Fn(
		&SkyEventPlan.Path,
		SkyEventPlan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let ChannelEmit = Emit::Write::Bytes::Fn(
		&ChannelPlan.Main.Path,
		ChannelPlan.Main.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let ChannelCompactEmit = Emit::Write::Bytes::Fn(
		&ChannelPlan.Compact.Path,
		ChannelPlan.Compact.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let ChannelTableEmit = Emit::Write::Bytes::Fn(
		&ChannelPlan.Table.Path,
		ChannelPlan.Table.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let ChannelEventEmit = Emit::Write::Bytes::Fn(
		&ChannelEventPlan.Path,
		ChannelEventPlan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let RouteEmit = Emit::Write::Bytes::Fn(
		&RoutePlan.Path,
		RoutePlan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let DefineEmit = Emit::Write::Bytes::Fn(
		&DefinePlan.Path,
		DefinePlan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let DiscardEmit = Emit::Write::Bytes::Fn(
		&DiscardPlan.Path,
		DiscardPlan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let StubEmit = Emit::Write::Bytes::Fn(
		&StubPlan.Path,
		StubPlan.Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let HandlerChanged = Show::Fn("sync-handlers", &[HandlerEmit]);

	let ChannelChanged = Show::Fn("sync-channels", &[SkyChannelEmit]);

	let SkyEventChanged = Show::Fn("sync-sky-events", &[SkyEventEmit]);

	let ChannelMirrorChanged = Show::Fn(
		"sync-channel-mirror",
		&[ChannelEmit, ChannelCompactEmit, ChannelTableEmit],
	);

	let ChannelEventChanged =
		Show::Fn("sync-channel-event", &[ChannelEventEmit]);

	let RouteChanged = Show::Fn("sync-channel-route", &[RouteEmit]);

	let DefineChanged = Show::Fn("sync-defines", &[DefineEmit]);

	let StubChanged = Show::Fn("sync-channel-stub", &[StubEmit]);

	let DiscardChanged = Show::Fn("sync-discard-vocabulary", &[DiscardEmit]);

	SkyChannel::Warn::Fn(&SkyChannelOutput.Channels);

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

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
use ::Generator::Codegen::Engine::Emit;
use ::Generator::Codegen::Engine::Show;
use super::super::{
	Registry::{Channel, ChannelEvent, Route, SkyChannel, SkyEvent, Stub},
	Vocabulary::{Define, Discard, Handler},
};
