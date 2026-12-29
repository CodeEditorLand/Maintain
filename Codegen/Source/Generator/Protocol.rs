//! # Codegen::Generator::Protocol: emit the Mountain/Vine RPC tables and Vine proto from Upstream.VSCodeProtocol
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol fact (`Store::Upstream::VSCodeProtocol` in `Target/Knowledge.redb`)
//!   and the typed policy (`Codegen::Generator::Protocol::Policy::Authored`),
//!   derive one `ExtHostRPC/<Shape>` handler row set plus its method, dispatch
//!   and gap rows and digests (`Rows::Derive`), render Mountain's
//!   `Configuration/Generated/Water/RPC.rs`, Vine's
//!   `Configuration/Generated/RPC.rs`, `Module.rs` and `Water.proto` from that
//!   one row set (`Render`), write each file through
//!   `Codegen::Engine::Emit::Write` only when bytes differ and `DryRun` is
//!   false, and publish the same rows as typed
//!   `Store::Derived::Kind::Protocol` rows after a real emit.
//! - `MUST` derive every row from the upstream protocol fact and the typed
//!   policy, never from the committed generated modules or a Water ledger
//!   (mechanism: only facts and policy are read).
//! - `MUST` emit Mountain's handler table, Vine's handler table and Vine's
//!   proto service from the same handler rows and digest (mechanism: one
//!   `Rows::Struct` passed to every renderer).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives
//!   `DryRun`, and the derived store is published only when `DryRun` is false).
//! - Refuses an absent or malformed protocol fact, an invalid policy row, a
//!   duplicate or malformed surface and a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not derive `MainThreadProtocol` ownership, wire or payload rows;
//!   `Codegen::Generator::MainThreadProtocol` owns those.
//! - Does not emit Mountain's surface table, contract or route files; those
//!   stay with their own owners.
//! - Does not compile the proto; Vine's build script compiles it.
//!
//! Schema index: `Protocol` declares its children and owns no definition of
//! its own.

mod Constants;

pub mod Derived;

pub mod Fn;

pub mod Policy;

pub mod Render;

pub mod Row;

pub mod Rows;

