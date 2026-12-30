//! # LibraryMaintain::Test::Codegen::TransportManifest: transport manifest coverage and parity
//!
//! ## Contract
//!
//! - `Manifest_Rows_Validate`: `DeriveTransport::Transport::Fn::Fn` derives the
//!   transport manifest model; every row validates through
//!   `Common::Transport::Manifest::Validate::Manifest`, the catalog builds, and
//!   no entry id, channel id or classification triple repeats.
//! - `Common_IPC_Channels_Covered`: every `Common::IPC::Channel::Enum::All()`
//!   wire has an `IPC/<wire>` entry with the channel's priority and an
//!   `IPC/<prefix>` channel declaring its method; the expected count comes from
//!   the SurfaceDescriptor measurement `IPC` family and the row-set coverage
//!   helper detects missing or extra entries.
//! - `Sky_Events_Covered`: every `Common::IPC::SkyEvent::Enum::All()` wire has
//!   a `SkyEvent/<wire>` Event entry naming its variant; the expected count
//!   comes from the SurfaceDescriptor measurement `SkyEvent` family.
//! - `Reverse_Routes_Covered`: every derived reverse route row has a
//!   `Reverse/<key>/<kind>` entry and is a method/event of the `Reverse`
//!   duplex channel; notification/request counts are derived from the rows.
//! - `Handlers_Covered`: every HandlerRegistry row is the `Handler.Wire` of
//!   some manifest entry; the row-set coverage helper detects missing or extra
//!   handler rows.
//! - `Effect_Claims_Covered`: every EffectClaims row either resolves against
//!   the manifest name index or is a classified `EffectClaim` row; no claim is
//!   both.
//! - `ChannelServer_Covered`: every ChannelServer `CHANNELS` pair either
//!   aliases an `IPC/<prefix>` channel or is a classified `ChannelServer` row.
//! - `Protocol_MainThread_Covered`: the 172 derived ExtHostRPC handlers (167
//!   channels, 5 classified empty shapes), 1037 methods, 565 dispatch entries
//!   and 3 gaps are covered; every method and dispatch row names a handler
//!   shape and every gap names a handler surface; all 75 Common Domain Route
//!   rows are classified; all 86 MainThreadProtocol shapes with methods and 565
//!   derived MainThreadProtocol rows are a channel/gap and a dispatch row.
//! - `Rest_Facts_Classified`: the 99 Rest channel rows (60 ChannelServer
//!   aliases, 39 classified), 170 proxy rows (62 reverse-referenced, 108
//!   classified), 136 surface rows and 196 command rows are each covered or
//!   classified exactly once.
//! - `NoHandBuiltRustText`: the Rust transport renderer and its helpers build
//!   `quote!` tokens formatted through `Hosted::Code::Pretty`, with no
//!   `push_str`/`Hosted::Rust` text splicing.
//! - `Coverage_Negative`: the row-set coverage helper rejects an empty
//!   expectation and reports missing and extra rows (negative control).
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
