//! # Derive::Transport: derive the transport manifest rows from the source tables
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
//!   - the typed `Derive::Reverse::Fn::Fn` rows through
//!     `Extract::Entry::Reverse::Fn` (the same derivation that renders
//!     `Generated/ReverseRoutes.ts`);
//!   - `Generated/Water/RPC.rs` through `Extract::Entry::WaterRPC::Fn` (172
//!     handlers, 1037 methods, 565 dispatch rows, 3 gaps),
//!     `Generated/Water/Route.rs` through `Extract::Entry::WaterRoute::Fn`
//!     (every `ROUTES` row; 176 at HEAD) and the generated
//!     `MainThreadProtocol.ts` `MainThreadMethodRows` through
//!     `Derive::Relay::Source::MainContext` (86 shapes with methods, 565
//!     methods) as the coverage cross-check;
//!   - `Generated/RPC.rs` and `Generated/Water.proto` of Vine through
//!     `Extract::Entry::VineShapes::Fn`/`Extract::Entry::ProtoShapes::Fn` as
//!     parity inputs for the Water RPC handler table;
//!   - the typed `HandlerRegistry.rs` table through
//!     `Extract::Entry::Handlers::Fn` (287 rows) and
//!     `Generated/Rest/EffectClaims.rs` through `Derive::Relay::Source::Claims`
//!     (805 rows);
//!   - `ChannelServer::Registry::CHANNELS` through
//!     `Extract::Entry::ChannelServer::Fn` (76 pairs).
//! - `Entries`: one row per IPC channel (588), one per handler-only wire (114),
//!   one per Sky event (192), one per reverse route (688) and one per Water RPC
//!   dispatch (565); an IPC row's `Handler` is the HandlerRegistry row for its
//!   wire, or the `Unhandled` marker when none exists.
//! - `Channels`: one `IPC/<prefix>` call channel per Common IPC prefix (98),
//!   the `Reverse` duplex channel, and one `ExtHostRPC/<Shape>` call channel
//!   per Water RPC handler with method rows (167); a shape with no methods is
//!   classified, never emitted as an empty channel.
//! - `Classified`: every source row that is not a manifest row: Water RPC
//!   gaps/empty shapes, Water route rows, ChannelServer pairs with no IPC
//!   prefix, ChannelStub rows, Rest channels without a ChannelServer route,
//!   proxies without a reverse route, surface/command inventory facts,
//!   MainContext rows without a channel/dispatch row, and effect claims that
//!   name no manifest row (pattern claims classified by kind, exact claims as
//!   unreferenced).
//! - `MUST` refuse a duplicate entry/channel id, an unresolved `ChannelID` or
//!   any malformed row: the model is validated with
//!   `Common::Transport::Manifest::Validate::Manifest` before it is returned
//!   (mechanism: `Result`).
//! - `MUST` refuse a Vine RPC shape or proto rpc set that differs from the
//!   Water RPC handler shape set: the three generated tables are one authority
//!   and drift is an error, never a second manifest row set (mechanism: set
//!   equality).
//! - Refuses an unreadable source, a malformed fact, an unparseable table or a
//!   validation failure as `Enum::Manifest` naming the cause.
//!
//! ## Limits
//!
//! - `MainThreadProtocol.ts` `MainThreadMethodRows` is read through
//!   `Derive::Relay::Source::MainContext`; its shape/method rows are a
//!   cross-check, so the ExtHostRPC channel methods come from `Water/RPC.rs`
//!   `METHODS` only and are not duplicated from the MainThreadProtocol table.
//!   The three Water metadata-only shapes with no methods are handled by the
//!   Water RPC empty-shape classification, not by this cross-check.
//! - `Vine/Generated/RPC.rs` and `Vine/Generated/Water.proto` are parity
//!   inputs, not a second row source; the manifest's ExtHostRPC rows come from
//!   the Water RPC tables they mirror.
//! - An IPC wire with no HandlerRegistry row is still a manifest row, with the
//!   `Unhandled` handler marker; it is not an error.
//! - Water route rows are route-selection facts, not callable rows; they are
//!   classified by kind, never emitted as entries.
//! - A `Prefix`, `Suffix` or `Gate` effect claim cannot name one transport row
//!   and is classified as a pattern; an exact claim that names no manifest row
//!   is classified as unreferenced.
//! - Reads the generated fact/table trees at derivation time; does not
//!   dispatch, encode or prove a handler executes.
//!
//! Because: the manifest is one projection of the tables that already own the
//! transport facts, so `Codegen::Output::Transport`,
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
