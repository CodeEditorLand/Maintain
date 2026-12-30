//! # DeriveTransport::Transport::Extract: the transport source tables read as data
//!
//! ## Contract
//!
//! - `Handlers(LandRoot)`: reads the typed `HandlerRegistry.rs` table into
//!   `Handler { FunctionName, WireName, File, Module }` rows.
//! - `Reverse(LandRoot)`: returns the typed `DeriveReverse::Reverse::Fn::Fn` rows
//!   (`Key`, `Kind`, `Shape`, `Proxy`, `Family`, `HandlerID`, `Source`), the
//!   same derivation that renders `Generated/ReverseRoutes.ts`, never by
//!   parsing the generated text.
//! - `Protocol(LandRoot)`: reads the typed `Store::Derived::Kind::Protocol`
//!   rows from `Target/Knowledge.redb` into handler, method, dispatch and gap
//!   `RPCRow`s.
//! - `CommonRoute()`: reads the Common `Domain::Route` preset, profile and
//!   overlay tables into `RouteRow { ID, Kind, Transport, Route }` rows and
//!   refuses a profile or overlay naming an unknown preset as `Enum::Manifest`.
//! - `ChannelServer(LandRoot)`: reads the `(vanilla, Mountain prefix)` pairs of
//!   `ChannelServer/Registry.rs` `CHANNELS` through `syn`.
//! - Refuses an unreadable, unparseable or malformed source with
//!   `Enum::Manifest` naming the file (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only the named constants and arrays; a differently named table is
//!   refused, never guessed.
//! - `Protocol` keeps the string cells only; the `Summary` row and its digests
//!   are skipped.

#[path = "Extract/Entry.rs"]
pub mod Entry;

#[path = "Extract/Path.rs"]
pub mod Path;

#[path = "Extract/Record.rs"]
pub mod Record;

#[path = "Extract/Source.rs"]
pub mod Source;
