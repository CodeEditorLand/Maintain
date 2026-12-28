//! # Derive: one upstream module into the behavioural IR
//!
//! ## Contract
//!
//! - `Schema index`: declares the projection context `Channel`, `Command`,
//!   `DTO`, `Define`, `Discard`, `Editor`, `Diff`, `Handler`, `IPC`,
//!   `Implementation`, `Provider`, `Registration`, `Relay`, `Reverse`, `Run`,
//!   `Runtime`, `SkyChannel`, `Stub`, `Table`, `Track` and `Transport`.
//! - `MUST` every projection hand over owned facts that outlive the parse;
//!   `Editor::Parse` owns the OXC arena for one call.
//! - Declares four category routers and re-exports each so `Derive::<Child>`
//!   keeps naming every projection context directly:
//!   - `Wire`: `Channel`, `SkyChannel`, `Relay`, `Reverse` and `Transport`.
//!   - `Analysis`: `Discard`, `Editor`, `Diff`, `Table` and `Track`.
//!   - `Projection`: `Command`, `DTO`, `Define`, `Handler`, `Implementation`,
//!     `IPC`, `Provider` and `Registration`.
//!   - `Lifecycle`: `Run`, `Runtime` and `Stub`.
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
