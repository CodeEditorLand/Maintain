//! # CodegenSync::Sync::Run::Fn: the one entry point for the Sync artefacts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render every artefact
//!   from its derived facts, hand each one to
//!   `Generator::Codegen::Engine::Emit::Write` (which compares and writes
//!   unless `DryRun`), print one line per output file and the channel warnings,
//!   and return whether any output changed. The channel mirror artefact owns
//!   three output files (`Channel.ts`, `Channel.Constants.ts` and
//!   `Channel.Table.ts`) printed under the one `sync-channel-mirror` class.
//!   The twelve Rust carrier artefacts (`Channel.rs`, `SkyEvent.rs`,
//!   `Priority.rs`, seven `Route/*.rs` const arrays and
//!   `FileRows.rs`/`DomainRows.rs`) splice Descriptor rows into their
//!   checked-in shells, self-stamp the producer banner and are written
//!   verbatim through `Hosted::File::Writes::WriteChanged::Fn` after the other
//!   artefacts so authored shell bytes are preserved.
//! - Every artefact probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Begin` before rendering: the material is the canonical digest
//!   of the source files or derived rows the artefact reads, the renderer
//!   identity/version names its renderer, and the producer is the Sync
//!   producer. A hit whose existing output still has its recorded SHA-256 skips
//!   rendering and writing; every artefact is probed first, missed artefacts
//!   render concurrently on the bounded ordered
//!   `Runtime::Pool::Ordered::Fn::Fn` pool in declaration order, then write
//!   through the one write stage in declaration order and record their
//!   pre-render markers on a real run. The Sky channel mirror scans its channel
//!   rows first because they feed `ChannelEvent` and the warnings, then keys
//!   the `SkyChannels.ts` template render on the canonical row digest plus the
//!   authored template source digest: a hit skips the template render while the
//!   rows still reach `ChannelEvent` and `Warn`.
//! - `MUST` render every artefact before the first write, so a failure in one
//!   generator leaves the tree untouched (mechanism: every `Begin` probe and
//!   parallel miss render precedes the first `Emit::Write`).
//! - `MUST` keep the printed class order `sync-handlers`, `sync-channels`,
//!   `sync-sky-events`, `sync-channel-mirror`, `sync-channel-event`,
//!   `sync-channel-route`, `sync-defines`, `sync-channel-stub`,
//!   `sync-discard-vocabulary`, `sync-ipc-carrier-channel`,
//!   `sync-ipc-carrier-sky-event`, `sync-ipc-carrier-priority`,
//!   `sync-ipc-carrier-route`, `sync-ipc-command-rows` (mechanism: the
//!   `Show::Fn` order).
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
//!   miss, never a stale hit. The Sky channel mirror's material is its
//!   canonical row digest plus the authored template source digest; a template
//!   edit invalidates the hit even though the compiled template is not a `.rs`
//!   source row.

/// One independent Sync render task run on the bounded ordered pool.
#[derive(Clone, Copy)]
enum Render_Task {
	SkyChannel,

	Handler,

	SkyEvent,

	Channel,

	ChannelEvent,

	Route,

	Define,

	Discard,

	Carrier,
}

/// One rendered Sync artefact or channel plan.
enum Rendered {
	SkyChannel(String),

	Handler(String),

	SkyEvent(String),

	Channel(Channel::Output::ChannelOutputRow),

	ChannelEvent(String),

	Route(String),

	Define(String),

	Discard(String),

	Carrier(Carrier::Output::CarrierOutputRow),
}

/// One artefact prepared before the first write.
enum Prepared {
	/// The pre-render cache verified the existing output: skip render and
	/// write.
	Hit(::Generator::Codegen::Engine::Emit::Struct::EngineEmit),

	/// A real miss: the ticket records the marker after the rendered bytes are
	/// written through the one write stage.
	Miss(::Generator::Codegen::Engine::Emit::Skip::Ticket, Vec<u8>),
}

/// Pair one pre-render decision with its rendered text (empty on a hit).
fn Prepared_From(
	At: &Path,

	Decision: Emit::Skip::Decision,

	Text: String,
) -> Prepared {
	match Decision {
		Emit::Skip::Decision::Hit => {
			Prepared::Hit(
				::Generator::Codegen::Engine::Emit::Struct::EngineEmit {
					Path: At.to_path_buf(),

					Changed: false,
				},
			)
		},

		Emit::Skip::Decision::Miss(Ticket) => {
			Prepared::Miss(Ticket, Text.into_bytes())
		},
	}
}

/// Write one prepared artefact through the one write stage and record its
/// pre-render marker on a real run.
fn Emit_Prepared(
	Prepared: Prepared,

	DryRun: bool,
) -> ErrorResultType<::Generator::Codegen::Engine::Emit::Struct::EngineEmit> {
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

/// Write one prepared carrier verbatim through `Hosted::File::Writes::WriteChanged::Fn`
/// (or compare without writing on a dry run) and record its pre-render marker
/// on a real run.
fn Emit_Prepared_Verbatim(
	At: PathBuf,

	Decision: Emit::Skip::Decision,

	Text: String,

	DryRun: bool,

	Label: &str,
) -> ErrorResultType<::Generator::Codegen::Engine::Emit::Struct::EngineEmit> {
	match Decision {
		Emit::Skip::Decision::Hit => {
			Ok(::Generator::Codegen::Engine::Emit::Struct::EngineEmit {
				Path: At,

				Changed: false,
			})
		},

		Emit::Skip::Decision::Miss(Ticket) => {
			if DryRun {
				let Changed =
					!Hosted::File::Writes::Same::Text(&At, &Text).unwrap_or(false);

				return Ok(
					::Generator::Codegen::Engine::Emit::Struct::EngineEmit {
						Path: At,

						Changed,
					},
				);
			}

			let Changed = Hosted::File::Writes::WriteChanged::Fn(&At, &Text)
				.map_err(|Why| {
					RuntimeErrorEnum::Manifest(format!("{Label}: {Why}"))
				})?;

			Ticket.Record(false);

			Ok(::Generator::Codegen::Engine::Emit::Struct::EngineEmit {
				Path: At,

				Changed,
			})
		},
	}
}

/// SHA-256 of one source directory tree through the shared provenance digest.
fn Directory_Material(LandRoot: &Path, Relative: &str) -> String {
	Hosted::Digest::Tree::Directory(&LandRoot.join(Relative))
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
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Stock_Channels =
		crate::Sync::Vocabulary::WireOwner::Fn::Stock_Rows(LandRoot)?;

	let Native_Host_Methods =
		crate::Sync::Vocabulary::WireOwner::Fn::Native_Host_Methods(LandRoot)?;

	let State_Changing =
		crate::Sync::Vocabulary::WireOwner::Fn::State_Changing_Notifications(
			LandRoot,
		)?;

	let Descriptor_Material = Emit::Skip::Digest_Material(&[
		&Emit::Skip::Digest_File(
			&LandRoot.join("Element/Common/Configuration/Source/IPC/Descriptor/Row.rs"),
		),
		&Emit::Skip::Digest_File(
			&LandRoot.join("Element/Common/Configuration/Source/IPC/Descriptor/Table.rs"),
		),
	]);

	let Handler_Material = Emit::Skip::Digest_Material(&[
		&Directory_Material(LandRoot, Handler::Constants::Source::Const),

		&Emit::Skip::Digest_File(
			&LandRoot.join(Handler::Constants::Vocabulary::Const),
		),

		&Directory_Material(
			LandRoot,

			::DeriveImplementation::Implementation::Path::Common::StoreVocabularyDirectory::Const,
		),

		&Emit::Skip::Digest_File(
			&LandRoot.join(Handler::Constants::Channel::Const),
		),

		&Emit::Skip::Digest_File(
			&LandRoot.join(crate::Sync::Vocabulary::WireOwner::Constants::Invoke),
		),

		&Emit::Skip::Digest_File(&LandRoot.join(
			"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs",
		)),

		&Emit::Skip::Digest_File(&LandRoot.join(
			"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/StockChannel.rs",
		)),

		&Emit::Skip::Digest_File(&LandRoot.join(
			"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/DisabledWire.rs",
		)),

		&Directory_Material(
			LandRoot,

			crate::Sync::Vocabulary::WireOwner::Constants::TierDefaults,
		),

		&Emit::Skip::Digest_Rows("sync-stock-channels", &Stock_Channels),

		&Emit::Skip::Digest_File(&LandRoot.join(
			crate::Sync::Vocabulary::WireOwner::Constants::NativeHostRouter,
		)),

		&Emit::Skip::Digest_Rows("sync-native-host-methods", &Native_Host_Methods),

		&Emit::Skip::Digest_File(&LandRoot.join(
			crate::Sync::Vocabulary::WireOwner::Constants::GenericNotificationDispatcher,
		)),

		&Emit::Skip::Digest_File(&LandRoot.join(
			crate::Sync::Vocabulary::WireOwner::Constants::SecretsEffect,
		)),

		&Emit::Skip::Digest_Rows("sync-state-changing-notifications", &State_Changing),

		Descriptor_Material.as_str(),
	]);

	let SkyEvent_Material = Descriptor_Material.clone();

	let Channel_Material = Descriptor_Material.clone();

	let Route_Material = Descriptor_Material.clone();

	let Define_Material = Emit::Skip::Digest_File(
		&LandRoot.join(Define::Constants::Source::Const),
	);

	let Discard_Material = Emit::Skip::Digest_Material(&[&Directory_Material(
		LandRoot,
		Discard::Constants::Source::Const,
	)]);

	let SkyChannelRows = ::DeriveSkyChannel::SkyChannel::Rows::Fn(LandRoot)?;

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

	let ChannelEvent_Material = Emit::Skip::Digest_Material(&[
		&Emit::Skip::Digest_Rows("sync-channel-event", &SkyChannelRows),
		Descriptor_Material.as_str(),
	]);

	let Handler_At = LandRoot.join(Handler::Constants::Destination::Const);

	let Handler_Decision = Emit::Skip::Begin(
		LandRoot,
		&Handler_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Vocabulary::Handler::Render/1",
		&Handler_Material,
	);

	let SkyEvent_At = LandRoot.join(SkyEvent::Constants::Destination::Const);

	let SkyEvent_Decision = Emit::Skip::Begin(
		LandRoot,
		&SkyEvent_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Registry::SkyEvent::Render/1",
		&SkyEvent_Material,
	);

	let Channel_Main_At = LandRoot.join(Channel::Constants::Destination::Const);

	let Channel_Compact_At = LandRoot.join(Channel::Constants::Compact::Const);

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
	.any(|Each| matches!(Each, Emit::Skip::Decision::Miss(_)));

	let ChannelEvent_At =
		LandRoot.join(ChannelEvent::Constants::Destination::Const);

	let ChannelEvent_Decision = Emit::Skip::Begin(
		LandRoot,
		&ChannelEvent_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Registry::ChannelEvent::Render/1",
		&ChannelEvent_Material,
	);

	let Route_At = LandRoot
		.join(::DeriveChannel::Channel::Route::Constants::Destination::Const);

	let Route_Decision = Emit::Skip::Begin(
		LandRoot,
		&Route_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Registry::Route::Render/1",
		&Route_Material,
	);

	let Define_At = LandRoot.join(Define::Constants::Destination::Const);

	let Define_Decision = Emit::Skip::Begin(
		LandRoot,
		&Define_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Vocabulary::Define::Render/1",
		&Define_Material,
	);

	let Discard_At = LandRoot.join(Discard::Constants::Destination::Const);

	let Discard_Decision = Emit::Skip::Begin(
		LandRoot,
		&Discard_At,
		super::Constants::Producer::Const,
		"Codegen::Sync::Vocabulary::Discard::Render/1",
		&Discard_Material,
	);

	let Carrier_Paths = [
		Carrier::Constants::Channel_Destination,
		Carrier::Constants::SkyEvent_Destination,
		Carrier::Constants::Priority_Destination,
		Carrier::Constants::Alias_Destination,
		Carrier::Constants::Predicate_Destination,
		Carrier::Constants::Tier_Destination,
		Carrier::Constants::Swallow_Destination,
		Carrier::Constants::StockChannel_Destination,
		Carrier::Constants::DisabledWire_Destination,
		Carrier::Constants::Pinned_Destination,
		Carrier::Constants::FileRows_Destination,
		Carrier::Constants::DomainRows_Destination,
	];

	let Carrier_Decisions: Vec<Emit::Skip::Decision> = Carrier_Paths
		.iter()
		.map(|Relative| {
			Emit::Skip::Begin(
				LandRoot,
				&LandRoot.join(*Relative),
				super::Constants::Producer::Const,
				Carrier::Constants::Renderer,
				&Descriptor_Material,
			)
		})
		.collect();

	let Carrier_Needs_Render = Carrier_Decisions
		.iter()
		.any(|Each| matches!(Each, Emit::Skip::Decision::Miss(_)));

	let mut Tasks: Vec<Render_Task> = Vec::new();

	if matches!(&SkyChannel_Decision, Emit::Skip::Decision::Miss(_)) {
		Tasks.push(Render_Task::SkyChannel);
	}

	if matches!(&Handler_Decision, Emit::Skip::Decision::Miss(_)) {
		Tasks.push(Render_Task::Handler);
	}

	if matches!(&SkyEvent_Decision, Emit::Skip::Decision::Miss(_)) {
		Tasks.push(Render_Task::SkyEvent);
	}

	if Channel_Needs_Render {
		Tasks.push(Render_Task::Channel);
	}

	if matches!(&ChannelEvent_Decision, Emit::Skip::Decision::Miss(_)) {
		Tasks.push(Render_Task::ChannelEvent);
	}

	if matches!(&Route_Decision, Emit::Skip::Decision::Miss(_)) {
		Tasks.push(Render_Task::Route);
	}

	if matches!(&Define_Decision, Emit::Skip::Decision::Miss(_)) {
		Tasks.push(Render_Task::Define);
	}

	if matches!(&Discard_Decision, Emit::Skip::Decision::Miss(_)) {
		Tasks.push(Render_Task::Discard);
	}

	if Carrier_Needs_Render {
		Tasks.push(Render_Task::Carrier);
	}

	let Rendered: Vec<Rendered> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Tasks,
		|Task: &Render_Task| -> ErrorResultType<Rendered> {
			match *Task {
				Render_Task::SkyChannel => {
					Ok(Rendered::SkyChannel(SkyChannel::Render::Fn(
						&SkyChannelRows,
					)?))
				},

				Render_Task::Handler => {
					Ok(Rendered::Handler(Handler::Fn::Fn(LandRoot)?.Text))
				},

				Render_Task::SkyEvent => {
					Ok(Rendered::SkyEvent(SkyEvent::Fn::Fn(LandRoot)?.Text))
				},

				Render_Task::Channel => {
					Ok(Rendered::Channel(Channel::Fn::Fn(LandRoot)?))
				},

				Render_Task::ChannelEvent => {
					Ok(Rendered::ChannelEvent(
						ChannelEvent::Fn::Fn(LandRoot, &SkyChannelRows)?.Text,
					))
				},

				Render_Task::Route => {
					Ok(Rendered::Route(
						::DeriveChannel::Channel::Route::Fn(LandRoot)?.Text,
					))
				},

				Render_Task::Define => {
					Ok(Rendered::Define(Define::Fn::Fn(LandRoot)?.Text))
				},

				Render_Task::Discard => {
					Ok(Rendered::Discard(Discard::Fn::Fn(LandRoot)?.Text))
				},

				Render_Task::Carrier => {
					Ok(Rendered::Carrier(Carrier::Fn::Fn(LandRoot)?))
				},
			}
		},
	)?;

	let mut SkyChannel_Text = String::new();

	let mut Handler_Text = String::new();

	let mut SkyEvent_Text = String::new();

	let mut Channel_Main_Text = String::new();

	let mut Channel_Compact_Text = String::new();

	let mut Channel_Table_Text = String::new();

	let mut ChannelEvent_Text = String::new();

	let mut Route_Text = String::new();

	let mut Define_Text = String::new();

	let mut Discard_Text = String::new();

	let mut Carrier_Plan: Option<Carrier::Output::CarrierOutputRow> = None;

	for Each in Rendered {
		match Each {
			Rendered::SkyChannel(Text) => SkyChannel_Text = Text,

			Rendered::Handler(Text) => Handler_Text = Text,

			Rendered::SkyEvent(Text) => SkyEvent_Text = Text,

			Rendered::Channel(Plan) => {
				Channel_Main_Text = Plan.Main.Text.clone();

				Channel_Compact_Text = Plan.Compact.Text.clone();

				Channel_Table_Text = Plan.Table.Text.clone();
			},

			Rendered::ChannelEvent(Text) => ChannelEvent_Text = Text,

			Rendered::Route(Text) => Route_Text = Text,

			Rendered::Define(Text) => Define_Text = Text,

			Rendered::Discard(Text) => Discard_Text = Text,

			Rendered::Carrier(Plan) => Carrier_Plan = Some(Plan),
		}
	}

	let Carrier_Plan = match Carrier_Plan {
		Some(Plan) => Plan,

		None => Carrier::Output::CarrierOutputRow::Empty(),
	};

	let Carrier_Texts = [
		Carrier_Plan.Channel.Text,
		Carrier_Plan.SkyEvent.Text,
		Carrier_Plan.Priority.Text,
		Carrier_Plan.Alias.Text,
		Carrier_Plan.Predicate.Text,
		Carrier_Plan.Tier.Text,
		Carrier_Plan.Swallow.Text,
		Carrier_Plan.StockChannel.Text,
		Carrier_Plan.DisabledWire.Text,
		Carrier_Plan.Pinned.Text,
		Carrier_Plan.FileRows.Text,
		Carrier_Plan.DomainRows.Text,
	];

	// Every artefact is rendered above before the first write below.
	let HandlerEmit = Emit_Prepared(
		Prepared_From(&Handler_At, Handler_Decision, Handler_Text),
		DryRun,
	)?;

	let SkyChannelEmit = Emit_Prepared(
		Prepared_From(&SkyChannel_At, SkyChannel_Decision, SkyChannel_Text),
		DryRun,
	)?;

	let SkyEventEmit = Emit_Prepared(
		Prepared_From(&SkyEvent_At, SkyEvent_Decision, SkyEvent_Text),
		DryRun,
	)?;

	let ChannelEmit = Emit_Prepared(
		Prepared_From(
			&Channel_Main_At,
			Channel_Main_Decision,
			Channel_Main_Text,
		),
		DryRun,
	)?;

	let ChannelCompactEmit = Emit_Prepared(
		Prepared_From(
			&Channel_Compact_At,
			Channel_Compact_Decision,
			Channel_Compact_Text,
		),
		DryRun,
	)?;

	let ChannelTableEmit = Emit_Prepared(
		Prepared_From(
			&Channel_Table_At,
			Channel_Table_Decision,
			Channel_Table_Text,
		),
		DryRun,
	)?;

	let ChannelEventEmit = Emit_Prepared(
		Prepared_From(
			&ChannelEvent_At,
			ChannelEvent_Decision,
			ChannelEvent_Text,
		),
		DryRun,
	)?;

	let RouteEmit = Emit_Prepared(
		Prepared_From(&Route_At, Route_Decision, Route_Text),
		DryRun,
	)?;

	let DefineEmit = Emit_Prepared(
		Prepared_From(&Define_At, Define_Decision, Define_Text),
		DryRun,
	)?;

	let DiscardEmit = Emit_Prepared(
		Prepared_From(&Discard_At, Discard_Decision, Discard_Text),
		DryRun,
	)?;

	let mut Carrier_Emits: Vec<
		::Generator::Codegen::Engine::Emit::Struct::EngineEmit,
	> = Vec::with_capacity(Carrier_Paths.len());

	for ((Relative, Decision), Text) in Carrier_Paths
		.iter()
		.zip(Carrier_Decisions.into_iter())
		.zip(Carrier_Texts.into_iter())
	{
		Carrier_Emits.push(Emit_Prepared_Verbatim(
			LandRoot.join(*Relative),
			Decision,
			Text,
			DryRun,
			Relative,
		)?);
	}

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

	let DiscardChanged = Show::Fn("sync-discard-vocabulary", &[DiscardEmit]);

	let ChannelCarrierChanged =
		Show::Fn("sync-ipc-carrier-channel", &Carrier_Emits[0..1]);

	let SkyEventCarrierChanged =
		Show::Fn("sync-ipc-carrier-sky-event", &Carrier_Emits[1..2]);

	let PriorityCarrierChanged =
		Show::Fn("sync-ipc-carrier-priority", &Carrier_Emits[2..3]);

	let RouteCarrierChanged =
		Show::Fn("sync-ipc-carrier-route", &Carrier_Emits[3..10]);

	let CommandRowsChanged =
		Show::Fn("sync-ipc-command-rows", &Carrier_Emits[10..12]);

	SkyChannel::Warn::Fn(&SkyChannelRows);

	Ok(HandlerChanged
		|| ChannelChanged
		|| SkyEventChanged
		|| ChannelMirrorChanged
		|| ChannelEventChanged
		|| RouteChanged
		|| DefineChanged
		|| DiscardChanged
		|| ChannelCarrierChanged
		|| SkyEventCarrierChanged
		|| PriorityCarrierChanged
		|| RouteCarrierChanged
		|| CommandRowsChanged)
}

use std::path::{Path, PathBuf};

use ::Generator::{
	Codegen::Engine::{Emit, Show},
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};

use super::super::{
	Registry::{Carrier, Channel, ChannelEvent, SkyChannel, SkyEvent},
	Vocabulary::{Define, Discard, Handler},
};
