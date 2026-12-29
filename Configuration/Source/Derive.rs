//! # Derive: one upstream module into the behavioural IR
//!
//! ## Contract
//!
//! - `Schema index`: declares the one projection context that stays in
//!   Maintain: `Implementation` (the implementation-state derivation, which
//!   depends on Maintain's generation registry and provenance digest owners).
//!   The self-contained contexts `Channel`, `Command`, `Diff`, `Discard`,
//!   `DTO`, `Editor`, `Define`, `FactKeys`, `Handler`, `IPC`, `Provider`,
//!   `Registration`, `Relay`, `Reverse`, `Run`, `Runtime`, `SkyChannel`,
//!   `Stub`, `Table`, `Track` and `Transport` live in the `Derive` leaf crate
//!   (`Element/Maintain/Derive`) and are consumed as `::Derive::<Child>`.
//! - `MUST` every projection hand over owned facts that outlive the parse;
//!   `::Derive::Editor::Parse` owns the OXC arena for one call.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Editor` owns the parse,
//!   extraction and lowering, and `Run` owns the end-to-end verb body and the
//!   plan write.
//! - Does not parse or lower anything itself.
//!
//! Schema index: `Derive` declares the projection context of the crate.

pub mod Implementation;
