//! # Derive: one upstream module into the behavioural IR
//!
//! ## Contract
//!
//! - `Schema index`: declares the projection contexts that stay in Maintain:
//!   `DTO`, `FactKeys`, `Implementation`, `Reverse`, `Run`, `Runtime`, `Track`
//!   and `Transport`. The self-contained contexts `Channel`, `Command`,
//!   `Diff`, `Discard`, `Editor`, `Define`, `Handler`, `IPC`, `Provider`,
//!   `Registration`, `Relay`, `SkyChannel`, `Stub` and `Table` live in the
//!   `Derive` leaf crate (`Element/Maintain/Derive`) and are consumed as
//!   `::Derive::<Child>`.
//! - `MUST` every projection hand over owned facts that outlive the parse;
//!   `::Derive::Editor::Parse` owns the OXC arena for one call.
//! - Declares four category routers and re-exports each so `Derive::<Child>`
//!   keeps naming every remaining projection context directly:
//!   - `Wire`: `Reverse` and `Transport`.
//!   - `Analysis`: `Track`.
//!   - `Projection`: `DTO` and `Implementation`.
//!   - `Lifecycle`: `Run` and `Runtime`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Editor` owns the parse,
//!   extraction and lowering, and `Run` owns the end-to-end verb body and the
//!   plan write.
//! - Does not parse or lower anything itself.
//!
//! Schema index: `Derive` declares the projection context of the crate.

pub mod Wire;

pub mod Analysis;

pub mod Projection;

pub mod Lifecycle;

pub mod FactKeys;

pub use Wire::*;
pub use Analysis::*;
pub use Projection::*;
pub use Lifecycle::*;
