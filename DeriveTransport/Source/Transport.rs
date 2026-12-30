//! # DeriveTransport::Transport: derive the transport manifest rows from the source tables
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Project::Model::Struct>`: derives one
//!   transport manifest from the existing source tables, reusing their row
//!   types and readers instead of a parallel hand list:
//!   - `Common::IPC::Channel::Enum::All()` (588 wires, their priority lane and
//!     `Channel::Route`/`ChannelStub::Table` policy) and
//!     `Common::IPC::SkyEvent::Enum::All()` (192 wires);
//!   - the Rest fact tree through `Build::Contract::Fact::Read::Fn`
//!     (`channels`, `proxies`, `services`, `schemas`, `surfaces`, `events`,
//!     `commands`), with the `channels` rows resolved against
//!     `ChannelServer::CHANNELS`, the `proxies` rows giving each reverse route
//!     its `ProxyRef`, the `schemas` rows giving its `ShapeRef::SchemaID`, the
//!     `services`/`events` rows giving each classified channel its service and
//!     event count, and the `surfaces`/`commands` rows classified as inventory
//!     facts;
//!   - the typed `DeriveReverse::Reverse::Fn::Fn` rows through
//!     `Extract::Entry::Reverse::Fn` (the same derivation that renders
//!     `Generated/ReverseRoutes.ts`);
//!   - the typed `Store::Derived::Kind::Protocol` rows published by
//!     `Maintain.Codegen.Protocol` through `Extract::Entry::Protocol::Fn` (172
//!     handlers, 1037 methods, 565 dispatch rows, 3 gaps), the Common
//!     `Domain::Route` tables through `Extract::Entry::CommonRoute::Fn` (23
//!     presets, 39 profiles, 13 overlays) and the typed
//!     `Store::Derived::Kind::MainThreadProtocol` rows published by
//!     `Maintain.Codegen.MainThreadProtocol` (86 shapes with methods, 565
//!     methods) as the coverage cross-check;
//!   - the typed `HandlerRegistry.rs` table through
//!     `Extract::Entry::Handlers::Fn` (287 rows) and
//!     `Generated/Rest/EffectClaims.rs` through `Derive::Relay::Source::Claims`
//!     (805 rows);
//!   - `ChannelServer::Registry::CHANNELS` through
//!     `Extract::Entry::ChannelServer::Fn` (76 pairs).
//! - `Entries`: one row per IPC channel (588), one per handler-only wire (114),
//!   one per Sky event (192), one per reverse route (688) and one per derived
//!   ExtHostRPC dispatch (565); an IPC row's `Handler` is the HandlerRegistry
//!   row for its wire, or the `Unhandled` marker when none exists.
//! - `Channels`: one `IPC/<prefix>` call channel per Common IPC prefix (98),
//!   the `Reverse` duplex channel, and one `ExtHostRPC/<Shape>` call channel
//!   per derived ExtHostRPC handler with method rows (167); a shape with no
//!   methods is classified, never emitted as an empty channel.
//! - `Classified`: every source row that is not a manifest row: derived
//!   protocol gaps/empty shapes, Common Domain Route rows, ChannelServer pairs
//!   with no IPC prefix, ChannelStub rows, Rest channels without a
//!   ChannelServer route, proxies without a reverse route, surface/command
//!   inventory facts, MainThreadProtocol rows without a channel/dispatch row,
//!   and effect claims that name no manifest row (pattern claims classified by
//!   kind, exact claims as unreferenced).
//! - `MUST` refuse a duplicate entry/channel id, an unresolved `ChannelID` or
//!   any malformed row: the model is validated with
//!   `Common::Transport::Manifest::Validate::Manifest` before it is returned
//!   (mechanism: `Result`).
//! - `MUST` refuse a derived protocol method row whose shape has no handler row
//!   and a gap row whose surface has no handler row: the Mountain RPC table,
//!   Vine RPC table and Vine proto are emitted from one row set by
//!   `Maintain.Codegen.Protocol`, so the typed rows are the single authority.
//! - Refuses an unreadable source, a malformed fact, an unparseable table or a
//!   validation failure as `Enum::Manifest` naming the cause.
//!
//! ## Limits
//!
//! - `Store::Derived::Kind::MainThreadProtocol` rows are a coverage
//!   cross-check, so the ExtHostRPC channel methods come from the derived
//!   `Protocol` method rows only and are not duplicated from the
//!   MainThreadProtocol table. The three metadata-only shapes with no methods
//!   are handled by the derived protocol empty-shape classification, not by
//!   this cross-check.
//! - The derived `Protocol` rows are read from `Target/Knowledge.redb`; no
//!   generated Mountain or Vine text file is parsed for protocol rows.
//! - An IPC wire with no HandlerRegistry row is still a manifest row, with the
//!   `Unhandled` handler marker; it is not an error.
//! - Common Domain Route rows are route-selection facts, not callable rows;
//!   they are classified by kind, never emitted as entries.
//! - A `Prefix`, `Suffix` or `Gate` effect claim cannot name one transport row
//!   and is classified as a pattern; an exact claim that names no manifest row
//!   is classified as unreferenced.
//! - Reads the generated fact/table trees at derivation time; does not
//!   dispatch, encode or prove a handler executes.
//!
//! Because: the manifest is one projection of the tables that already own the
//! transport facts, so `CodegenTransport::Output::Transport`,
//! `Gate::Check::Surface::Codegen_Check::Fn` and the Maintain coverage tests
//! compare the same rows.

#[path = "Transport/Extract.rs"]
pub mod Extract;

#[path = "Transport/Fn.rs"]
pub mod Fn;

#[path = "Transport/Path.rs"]
pub mod Path;

#[path = "Transport/Policy.rs"]
pub mod Policy;

#[path = "Transport/Project.rs"]
pub mod Project;
