//! # Derive::Transport::Extract: the transport source tables read as data
//!
//! ## Contract
//!
//! - `Handlers(LandRoot)`: reads the typed `HandlerRegistry.rs` table into
//!   `Handler { FunctionName, WireName, File, Module }` rows.
//! - `Reverse(LandRoot)`: returns the typed `Derive::Reverse::Fn::Fn` rows
//!   (`Key`, `Kind`, `Shape`, `Proxy`, `Family`, `HandlerID`, `Source`), the
//!   same derivation that renders `Generated/ReverseRoutes.ts`, never by
//!   parsing the generated text.
//! - `WaterRPC(LandRoot)`: reads `HANDLERS`, `METHODS`, `DISPATCH` and `GAPS`
//!   from the generated `Water/RPC.rs` through `syn` into `RPCRow` rows.
//! - `WaterRoute(LandRoot)`: reads `ROUTES` from the generated `Water/Route.rs`
//!   through `syn` into `RouteRow { ID, Kind, Transport, Route }` rows.
//! - `VineShapes(LandRoot)`: reads the `HANDLERS` shapes of Vine's generated
//!   `RPC.rs`; `ProtoShapes(LandRoot)`: reads the `rpc <Shape>(` names of
//!   Vine's generated `Water.proto`. Both are parity inputs for the Water RPC
//!   handler table, never a second manifest row source.
//! - `ChannelServer(LandRoot)`: reads the `(vanilla, Mountain prefix)` pairs of
//!   `ChannelServer/Registry.rs` `CHANNELS` through `syn`.
//! - Refuses an unreadable, unparseable or malformed source with
//!   `Enum::Manifest` naming the file (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only the named constants and arrays; a differently named table is
//!   refused, never guessed.
//! - `WaterRPC` keeps the string cells only; numeric or computed fields are
//!   ignored.
//! - `ProtoShapes` reads `rpc` declarations line by line; a computed or
//!   multi-line rpc name is not supported (the generated proto never emits
//!   one).

#[path = "Extract/Entry.rs"]
pub mod Entry;

#[path = "Extract/Path.rs"]
pub mod Path;

#[path = "Extract/Record.rs"]
pub mod Record;

#[path = "Extract/Source.rs"]
pub mod Source;
