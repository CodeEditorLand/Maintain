//! # LibraryMaintain::Test::Codegen::TransportManifest: transport manifest coverage and parity
//!
//! ## Contract
//!
//! - `Manifest_Rows_Validate`: `Derive::Transport::Fn::Fn` derives 2144 entries
//!   and 266 channels, every row validates through
//!   `Common::Transport::Manifest::Validate::Manifest`, the catalog builds, and
//!   no entry id, channel id or classification triple repeats.
//! - `Common_IPC_Channels_Covered`: every one of the 588
//!   `Common::IPC::Channel::Enum::All()` wires has an `IPC/<wire>` entry with
//!   the channel's priority and an `IPC/<prefix>` channel declaring its method.
//! - `Sky_Events_Covered`: every one of the 192
//!   `Common::IPC::SkyEvent::Enum::All()` wires has a `SkyEvent/<wire>` Event
//!   entry naming its variant.
//! - `Reverse_Routes_Covered`: every one of the 688 generated reverse rows (347
//!   notifications, 341 requests, 684 keys) has a `Reverse/<key>/<kind>` entry
//!   and is a method/event of the `Reverse` duplex channel.
//! - `Handlers_Covered`: every one of the 287 HandlerRegistry rows is the
//!   `Handler.Wire` of some manifest entry.
//! - `Effect_Claims_Covered`: every one of the 805 EffectClaims rows either
//!   resolves against the manifest name index or is a classified `EffectClaim`
//!   row; no claim is both.
//! - `ChannelServer_Covered`: every one of the 76 ChannelServer `CHANNELS`
//!   pairs either aliases an `IPC/<prefix>` channel (71) or is a classified
//!   `ChannelServer` row (5).
//! - `Protocol_MainThread_Covered`: the 172 derived ExtHostRPC handlers (167
//!   channels, 5 classified empty shapes), 1037 methods, 565 dispatch entries
//!   and 3 gaps are covered; every method and dispatch row names a handler
//!   shape and every gap names a handler surface; all 75 Common Domain Route rows are
//!   classified; all 86 MainThreadProtocol shapes with methods and 565 derived
//!   MainThreadProtocol rows are a channel/gap and a dispatch row.
//! - `Rest_Facts_Classified`: the 99 Rest channel rows (60 ChannelServer
//!   aliases, 39 classified), 170 proxy rows (62 reverse-referenced, 108
//!   classified), 136 surface rows and 196 command rows are each covered or
//!   classified exactly once.
//! - `Generated_Files_Carry_Manifest`: the committed Rust manifest carries the
//!   producer banner, the derived row counts, parses as Rust and declares the
//!   packed `ENTRY_COLUMNS`/`CHANNEL_COLUMNS` tables, the shared string pools
//!   and the `Entries()`, `Channels()` and `Catalog()` exports.
//! - `Codegen_DryRun_Unchanged`: `Codegen::Output::Transport::Fn::Fn(root,
//!   true)` reports no change and leaves the Rust manifest byte-identical; the
//!   generator is wired into `Codegen::Engine::All::Operations::Const` and
//!   `Codegen::Engine::Run::Fn`.
//! - `NoHandBuiltRustText`: the Rust transport renderer and its helpers build
//!   `quote!` tokens formatted through `Hosted::Code::Pretty`, with no
//!   `push_str`/`Hosted::Rust` text splicing.
//! - `MUST` fail on any uncovered, duplicate or stale row (mechanism: equality
//!   assertions and `expect`).
//!
//! ## Limits
//!
//! - Reads the committed tree; it does not write or regenerate any file.
//! - Static source/fact inspection only; the generated TypeScript dispatch
//!   graph is checked by the generator's own parser gate, not compiled here.
//!
//! Because: the manifest is one projection of the tables that own the
//! transport facts, so coverage is a join of the source tables against the
//! derived rows and the committed outputs.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "TransportManifest/Contract.rs"]
pub mod Contract;

#[path = "TransportManifest/Coverage.rs"]
pub mod Coverage;

#[path = "TransportManifest/Generated.rs"]
pub mod Generated;

#[path = "TransportManifest/Support.rs"]
pub mod Support;
