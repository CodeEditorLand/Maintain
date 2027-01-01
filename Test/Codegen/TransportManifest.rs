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
//!   `Reverse/<key>/<kind>` entry and is a method/event of the `Reverse` duplex
//!   channel; notification/request counts are derived from the rows.
//! - `Handlers_Covered`: every HandlerRegistry row is the `Handler.Wire` of
//!   some manifest entry; the row-set coverage helper detects missing or extra
//!   handler rows.
//! - `Effect_Claims_Covered`: every EffectClaims row either resolves against
//!   the manifest name index or is a classified `EffectClaim` row; no claim is
//!   both.
//! - `ChannelServer_Covered`: every ChannelServer `CHANNELS` pair either
//!   aliases an `IPC/<prefix>` channel or is a classified `ChannelServer` row.
//! - `Protocol_MainThread_Covered`: every derived ExtHostRPC handler shape is a
//!   channel or classified empty shape, every method and dispatch row names a
//!   handler shape, every gap names a handler surface, every Common Domain
//!   Route row is classified, and every derived MainThreadProtocol shape with
//!   methods is a channel/gap and dispatch row; counts come from the derived
//!   rows, not hand literals.
//! - `Rest_Facts_Classified`: every Rest channel, proxy, surface and command
//!   fact row is covered or classified exactly once; counts come from the fact
//!   rows, not hand literals.
//! - `Command_Dispatch_Covered`: every unique command dispatch row in the Rest
//!   contribution projection has exactly one `Command` SurfaceDescriptor row
//!   carrying Source/Owner/Dispatch/Reply/Reason and the merged Side in its
//!   policy slots (Provider/ReplyPolicy/Owner/Guard/Match), no catalog command
//!   is missing, and disabled rows stay typed-disabled with a reason.
//! - `Policy_Rows_Covered`: the SurfaceDescriptor projection carries every
//!   SwallowPolicy row (pattern + `SWALLOW/DISCARD:<Owner>` Guard), SkyEvent
//!   row (Shape SkyEvent, Member = wire) and DisablePolicy row (3 Witness + 2
//!   Retained from Common::Disable::Policy, Implementation Disabled, State
//!   Owned, Verification None), plus Reverse rows with proxy Handle/Key fields,
//!   NoRendererSink rows (one per `Common::Surface::Policy::NoSink_Routes` row,
//!   ReplyPolicy RefuseNoRenderer, Disabled/Owned/None) and Surface rows
//!   classified by effective provider (Discard -> Disabled/Owned/None, Native
//!   -> Native, Relay -> Bridge, RowState Override for authored overrides);
//!   counts come from the Common owners. MainThreadProtocol rows carry
//!   RefuseNoRenderer or NoReply, never AwaitRenderer.
//! - `Coverage_Negative`: the row-set coverage helper rejects an empty
//!   expectation and reports missing and extra rows (negative control).
//! - `SurfaceGraph` (`Graph_Edges_Match_Closure_Graph_One_To_One`,
//!   `Graph_Edges_Negative_Controls`,
//!   `Graph_Projections_Emit_Typed_Edges_And_Consumer_Lookups`,
//!   `Graph_Derived_Rows_Publish_Edge_And_Graph_Summary`): every descriptor row
//!   yields its universal Graph edges 1:1, negative controls refuse missing/
//!   duplicate/extra/unknown/empty/orphan edges, both projections carry the
//!   edge constants + consumer lookups, and edge rows + GraphSummary publish
//!   into the existing SurfaceDescriptor derived kind.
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

#[path = "TransportManifest/SurfaceGraph.rs"]
pub mod SurfaceGraph;
