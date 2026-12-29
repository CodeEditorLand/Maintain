//! # Codegen::Generator::Surface: emit Mountain's surface table, contract, index and override mirror
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   facts (`Store::Upstream::VSCodeProtocol`, `Store::Upstream::VSCodeDTSSurface`
//!   and `Store::Upstream::VSCodeSchema` in `Target/Knowledge.redb`) and the
//!   typed policy (`Codegen::Generator::Surface::Policy::Authored`), derive the
//!   declared `VSCodeAPI/*`, `ExtHostRPC/*` and `Node/*` surface rows plus the
//!   authored override rows and recorded Native handler rows (`Rows::Derive`),
//!   render Mountain's `Configuration/Generated/Surface/Surfaces.rs`,
//!   `Contract.rs`, slim `Module.rs` and `Configuration/Override/Surface/
//!   Surfaces.rs` (`Render`), write each file through
//!   `Codegen::Engine::Emit::Write` only when bytes differ and `DryRun` is
//!   false, and publish the same rows as typed `Store::Derived::Kind::Surface`
//!   rows after a real emit.
//! - `MUST` derive every row from the upstream facts and the typed policy, never
//!   from the committed generated modules, a Water ledger or a probe ledger
//!   (mechanism: only facts and policy are read).
//! - `MUST` emit every declared surface from facts, not a probe-corroborated
//!   subset (mechanism: `Rows::Derive` reads the complete upstream fact sets).
//! - `MUST` preserve the row fields `Surface`, `Tile`, `Match`, `Provider`,
//!   `State`, the `Contract::Registry` `Find`/`Native`/`Handle` dispatch and
//!   the precedence Manual tile -> override row -> generated row -> relay
//!   (mechanism: the rendered contract and row tables keep the exact shapes).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`,
//!   and the derived store is published only when `DryRun` is false).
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