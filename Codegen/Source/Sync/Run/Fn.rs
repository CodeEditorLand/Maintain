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
//! - Every artefact probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Begin` before rendering: the material is the canonical digest
//!   of the source files or derived rows the artefact reads, the renderer
//!   identity/version names its renderer, and the producer is the Sync
//!   producer. A hit whose existing output still has its recorded SHA-256 skips
//!   rendering and writing; a miss renders before the first write, then writes
//!   through the one write stage and records the pre-render marker on a real
//!   run. The Sky channel mirror scans its channel rows first because they feed
//!   `ChannelEvent` and the warnings, then keys the `SkyChannels.ts` template
//!   render on the canonical row digest plus the authored template source
//!   digest: a hit skips the template render while the rows still reach
//!   `ChannelEvent` and `Warn`.
//! - `MUST` render every artefact before the first write, so a failure in one
//!   generator leaves the tree untouched (mechanism: every `Prepare`/`Begin` and
//!   miss render precedes the first `Emit::Write`).
//! - `MUST` keep the printed class order `sync-handlers`, `sync-channels`,
//!   `sync-sky-events`, `sync-channel-mirror`, `sync-channel-event`,
//!   `sync-channel-route`, `sync-defines`, `sync-channel-stub`,
//!   `sync-discard-vocabulary` (mechanism: the `Show::Fn` order).
//! - `MUST` print the channel warnings after the artefact lines (mechanism:
//!   `SkyChannel::Warn` after the `Show::Fn` calls).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing; `Ticket::Record` is a no-op on a
//!   dry run).
//!
//! ## Limits
//!
//! - Does not choose or validate a destination path; each artefact child owns
//!   the path it returns.
//! - Does not verify the generated TypeScript compiles itself; the shared
//!   `Emit::Write` write stage gates each changed `.ts` output once at its real
//!   path.
//! - The material over-approximates rows with the source-file or directory
//!   digest most artefacts read; an unrelated edit in the handler tree causes a
//!   miss, never a stale hit. The Sky channel mirror's material is its canonical
//!   row digest plus the authored template source digest; a template edit
//!   invalidates the hit even though the compiled template is not a `.rs`
//!   source row.

/// One artefact prepared before the first write.
enum Prepared {
	/// The pre-render cache verified the existing output: skip render and write.
	Hit(::Generator::Codegen::Engine::Emit::Struct::Struct),

	/// A real miss: the ticket records the marker after the rendered bytes are
	/// written through the one write stage.
	Miss(::Generator::Codegen::Engine::Emit::Skip::Ticket, Vec<u8>),
}

/// Probe one artefact before rendering: a hit returns the unchanged emit, a
/// miss renders its text now and defers the write to `Emit_Prepared`.
fn Prepare(
	LandRoot:&Path,

	At:&Path,

	Renderer:&str,

	Material:&str,

	Render:impl FnOnce() -> Type<String>,
) -> Type<Prepared> {
	match ::Generator::Codegen::Engine::Emit::Skip::Begin(
		LandRoot,
		At,
		super::Constants::Producer::Const,
		Renderer,
		Material,
	) {
		::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => {
			Ok(Prepared::Hit(
				::Generator::Codegen::Engine::Emit::Struct::Struct {
					Path:At.to_path_buf(),

					Changed:false,
				},
			))
		},

		::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(Ticket) => {
			let Text = Render()?;

			Ok(Prepared::Miss(Ticket, Text.into_bytes()))
		},
	}
}

/// Write one prepared artefact through the one write stage and record its
/// pre-render marker on a real run.
fn Emit_Prepared(
	Prepared:Prepared,

	DryRun:bool,
) -> Type<::Generator::Codegen::Engine::Emit::Struct::Struct> {
	match Prepared {
		Prepared::Hit(Emitted) => Ok(Emitted),

		Prepared::Miss(Ticket, Bytes) => {
			let Emitted = Emit::Write::Bytes::Fn(
				Ticket.Path(),
				Bytes,
				super::Constants::Producer::Const,
				DryRun,
				None,
			)?;

			Ticket.Record(DryRun);

			Ok(Emitted)
		},
	}
}

/// Write one decided mirror artefact: a hit stays unchanged, a miss
/// writes its rendered text and records the pre-render marker.
fn Emit_Decided(
	At:&Path,

	Text:String,

	Decision: ::Generator::Codegen::Engine::Emit::Skip::Decision,

	DryRun:bool,
) -> Type<::Generator::Codegen::Engine::Emit::Struct::Struct> {
	match Decision {
		::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => {
			Ok(::Generator::Codegen::Engine::Emit::Struct::Struct {
				Path:At.to_path_buf(),

				Changed:false,
			})
		},

		::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(Ticket) => {
			let Emitted = Emit::Write::Bytes::Fn(
				At,
				Text.into_bytes(),
				super::Constants::Producer::Const,
				DryRun,
				None,
			)?;

			Ticket.Record(DryRun);

			Ok(Emitted)
		},
	}
}

/// SHA-256 of one source directory tree through the shared provenance digest.
fn Directory_Material(LandRoot:&Path, Relative:&str) -> String {
	::Generator::Provenance::Digest::Directory(&LandRoot.join(Relative))
		.map(|(SHA, _)| SHA)
		.unwrap_or_default()
}

/// Render every artefact, compare, write unless `DryRun`, and report.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source tree cannot be read, a scan yields
/// no rows where the source requires them, or a generated file cannot be
/// rendered, validated or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Handler_Material = Emit::Skip::Digest_Material(&[
		&Directory_Material(LandRoot, Handler::Constants::Source::Const),
		&Emit::Skip::Digest_File(
			&LandRoot.join(Handler::Constants::Vocabulary::Const),
		),
		&Emit::Skip::Digest_File(
			&LandRoot.join(Handler::Constants::Channel::Const),
		),
	]);

	let SkyEvent_Material = Emit::Skip::Digest_File(
		&LandRoot.join(SkyEvent::Constants::Source::Const),
	);

	let Channel_Material = Emit::Skip::Digest_Material(&[
		&Emit::Skip::Digest_File(
			&LandRoot.join(Channel::Constants::Source::Const),
		),
		&Emit::Skip::Digest_File(
			&LandRoot.join(Channel::Constants::Aliases::Const),
		),
	]);

	let Route_Material = Emit::Skip::Digest_File(
		&LandRoot.join(Route::Constants::Source::Const),
	);

	let Define_Material = Emit::Skip::Digest_File(
		&LandRoot.join(Define::Constants::Source::Const),
	);

	let Discard_Material = Emit::Skip::Digest_Material(&[
		&Directory_Material(LandRoot, Discard::Constants::Source::Const),
	]);

	let Stub_Material = Emit::Skip::Digest_File(
		&LandRoot.join(Stub::Constants::Source::Const),
	);

	let SkyChannelRows = SkyChannel::Rows::Fn(LandRoot)?;

	let SkyChannel_Row_Material =
		Emit::Skip::Digest_Rows("sync-channels", &SkyChannelRows);

	let SkyChannel_Template_Material = Emit::Skip::Digest_Material(&[
		SkyChannel::Constants::TemplateSource::Const,
	]);

	let SkyChannel_Material = Emit::Skip::Digest_Material(&[
		SkyChannel_Row_Material.as_str(),
		SkyChannel_Template_Material.as_str(),
	]);

	let SkyChannel_At =
		LandRoot.join(SkyChannel::Constants::Destination::Const);

	let SkyChannel_Decision = Emit::Skip::Begin(
		LandRoot,
		&SkyChannel_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Registry::SkyChannel::Render/1",
		&SkyChannel_Material,
	);

	let SkyChannel_Text = match &SkyChannel_Decision {
		Emit::Skip::Decision::Miss(_) => {
			SkyChannel::Render::Fn(&SkyChannelRows)?
		},

		Emit::Skip::Decision::Hit => String::new(),
	};

	let ChannelEvent_Material = Emit::Skip::Digest_Material(&[
		&Emit::Skip::Digest_Rows(
			"sync-channel-event",
			&SkyChannelRows,
		),
		&Emit::Skip::Digest_File(
			&LandRoot.join(ChannelEvent::Constants::ChannelSource::Const),
		),
		&Emit::Skip::Digest_File(
			&LandRoot.join(ChannelEvent::Constants::SkyEventSource::Const),
		),
	]);

	let Handler_Prepared = Prepare(
		LandRoot,
		&LandRoot.join(Handler::Constants::Destination::Const),
		"Codegen::Sync::Vocabulary::Handler::Render/1",
		&Handler_Material,
		|| Ok(Handler::Fn::Fn(LandRoot)?.Text),
	)?;

	let SkyEvent_Prepared = Prepare(
		LandRoot,
		&LandRoot.join(SkyEvent::Constants::Destination::Const),
		"Codegen::Sync::Registry::SkyEvent::Render/1",
		&SkyEvent_Material,
		|| Ok(SkyEvent::Fn::Fn(LandRoot)?.Text),
	)?;

	let Channel_Main_At =
		LandRoot.join(Channel::Constants::Destination::Const);

	let Channel_Compact_At =
		LandRoot.join(Channel::Constants::Compact::Const);

	let Channel_Table_At = LandRoot.join(Channel::Constants::Table::Const);

	let Channel_Main_Decision = Emit::Skip::Begin(
		LandRoot,
		&Channel_Main_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Registry::Channel::RenderMain/1",
		&Channel_Material,
	);

	let Channel_Compact_Decision = Emit::Skip::Begin(
		LandRoot,
		&Channel_Compact_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Registry::Channel::RenderCompact/1",
		&Channel_Material,
	);

	let Channel_Table_Decision = Emit::Skip::Begin(
		LandRoot,
		&Channel_Table_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Registry::Channel::RenderTable/1",
		&Channel_Material,
	);

	let Channel_Needs_Render = [
		&Channel_Main_Decision,
		&Channel_Compact_Decision,
		&Channel_Table_Decision,
	]
	.iter()
	.any(|Each| {
		matches!(Each, Emit::Skip::Decision::Miss(_))
	});

	let ChannelPlan = match Channel_Needs_Render {
		true => Some(Channel::Fn::Fn(LandRoot)?),

		false => None,
	};

	let Channel_Main_Text = ChannelPlan
		.as_ref()
		.map(|Each| Each.Main.Text.clone())
		.unwrap_or_default();

	let Channel_Compact_Text = ChannelPlan
		.as_ref()
		.map(|Each| Each.Compact.Text.clone())
		.unwrap_or_default();

	let Channel_Table_Text = ChannelPlan
		.as_ref()
		.map(|Each| Each.Table.Text.clone())
		.unwrap_or_default();

	let ChannelEvent_Prepared = Prepare(
		LandRoot,
		&LandRoot.join(ChannelEvent::Constants::Destination::Const),
		"Codegen::Sync::Registry::ChannelEvent::Render/1",
		&ChannelEvent_Material,
		|| Ok(ChannelEvent::Fn::Fn(LandRoot, &SkyChannelRows)?.Text),
	)?;

	let Route_Prepared = Prepare(
		LandRoot,
		&LandRoot.join(Route::Constants::Destination::Const),
		"Codegen::Sync::Registry::Route::Render/1",
		&Route_Material,
		|| Ok(Route::Fn::Fn(LandRoot)?.Text),
	)?;

	let Define_Prepared = Prepare(
		LandRoot,
		&LandRoot.join(Define::Constants::Destination::Const),
		"Codegen::Sync::Vocabulary::Define::Render/1",
		&Define_Material,
		|| Ok(Define::Fn::Fn(LandRoot)?.Text),
	)?;

	let Discard_Prepared = Prepare(
		LandRoot,
		&LandRoot.join(Discard::Constants::Destination::Const),
		"Codegen::Sync::Vocabulary::Discard::Render/1",
		&Discard_Material,
		|| Ok(Discard::Fn::Fn(LandRoot)?.Text),
	)?;

	let Stub_Prepared = Prepare(
		LandRoot,
		&LandRoot.join(Stub::Constants::Destination::Const),
		"Codegen::Sync::Registry::Stub::Render/1",
		&Stub_Material,
		|| Ok(Stub::Fn::Fn(LandRoot)?.Text),
	)?;

	// Every artefact is rendered above before the first write below.
	let HandlerEmit = Emit_Prepared(Handler_Prepared, DryRun)?;

	let SkyChannelEmit = Emit_Decided(
		&SkyChannel_At,
		SkyChannel_Text,
		SkyChannel_Decision,
		DryRun,
	)?;

	let SkyEventEmit = Emit_Prepared(SkyEvent_Prepared, DryRun)?;

	let ChannelEmit = Emit_Decided(
		&Channel_Main_At,
		Channel_Main_Text,
		Channel_Main_Decision,
		DryRun,
	)?;

	let ChannelCompactEmit = Emit_Decided(
		&Channel_Compact_At,
		Channel_Compact_Text,
		Channel_Compact_Decision,
		DryRun,
	)?;

	let ChannelTableEmit = Emit_Decided(
		&Channel_Table_At,
		Channel_Table_Text,
		Channel_Table_Decision,
		DryRun,
	)?;

	let ChannelEventEmit = Emit_Prepared(ChannelEvent_Prepared, DryRun)?;

	let RouteEmit = Emit_Prepared(Route_Prepared, DryRun)?;

	let DefineEmit = Emit_Prepared(Define_Prepared, DryRun)?;

	let DiscardEmit = Emit_Prepared(Discard_Prepared, DryRun)?;

	let StubEmit = Emit_Prepared(Stub_Prepared, DryRun)?;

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

	SkyChannel::Warn::Fn(&SkyChannelRows);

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
