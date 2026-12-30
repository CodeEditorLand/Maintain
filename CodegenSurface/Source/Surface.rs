//! # Codegen::Generator::Surface: emit Mountain's surface table, contract, index and override mirror
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   facts (`Store::Upstream::VSCodeProtocol`,
//!   `Store::Upstream::VSCodeDTSSurface` and `Store::Upstream::VSCodeSchema` in
//!   `Target/Knowledge.redb`) and the typed policy
//!   (`Codegen::Generator::Surface::Policy::Authored`), derive the declared
//!   `VSCodeAPI/*`, `ExtHostRPC/*` and `Node/*` surface rows plus the authored
//!   override rows and recorded Native handler rows (`Rows::Derive`), render
//!   Mountain's `Configuration/Generated/Surface/Surfaces.rs`, `Contract.rs`,
//!   slim `Module.rs` and `Configuration/Override/Surface/ Surfaces.rs`
//!   (`Render`), write each missed file through
//!   `Output::Batch::Bytes` (shared `Emit::Skip::Begin`/`Emit::Write` with
//!   ordered writes) only when bytes differ and `DryRun` is false, and publish
//!   the same rows as typed `Store::Derived::Kind::Surface` rows after a real
//!   emit.
//! - `MUST` derive every row from the upstream facts and the typed policy,
//!   never from the committed generated modules or a probe ledger (mechanism:
//!   only facts and policy are read).
//! - `MUST` emit every declared surface from facts, not a probe-corroborated
//!   subset (mechanism: `Rows::Derive` reads the complete upstream fact sets).
//! - `MUST` preserve the row fields `Surface`, `Tile`, `Match`, `Provider`,
//!   `State`, the `Contract::Registry` `Find`/`Native`/`Handle` dispatch and
//!   the precedence Manual tile -> override row -> generated row -> relay
//!   (mechanism: the rendered contract and row tables keep the exact shapes).
//! - Each rendered file probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical facts/policy
//!   material (the serialized protocol, d.ts surface and schema fact digests and
//!   the `Policy::Path` source digest), its renderer identity/version and the
//!   generator producer before rendering; a hit whose existing output still has
//!   its recorded SHA-256 skips rendering and writing, missed files render
//!   concurrently on the bounded ordered pool, then write through the one write
//!   stage in declaration order and record their pre-render markers on a real
//!   run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Skip::Fn` receives
//!   `DryRun`, `Ticket::Record` is a no-op on a dry run, and the derived store
//!   is published only when `DryRun` is false).
//! - Refuses an absent or malformed fact, an invalid policy row, an override or
//!   shortcut surface that is not declared, a duplicate row and a write or
//!   publish failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not emit `RPC.rs` or the Vine outputs; `Codegen::Generator::Protocol`
//!   owns the ExtHostRPC handler/method/dispatch/gap tables and the Vine tree.
//! - Does not emit `Route.rs`, `Matrix.rs` or per-surface default modules; the
//!   route tables live in `Common::Domain::Route` and the generated tree holds
//!   only `Contract.rs`, `Surfaces.rs`, `RPC.rs` and `Module.rs`.
//! - Does not compile-check the rendered Rust beyond `Hosted::Code::Pretty`;
//!   the Rust compile happens in Mountain.
//!
//! Schema index: `Surface` declares its children and owns no definition of its
//! own.

pub mod Constants;

pub mod Derived;

pub mod Fn;

pub mod Policy;

pub mod Render;

pub mod Row;

pub mod Rows;
