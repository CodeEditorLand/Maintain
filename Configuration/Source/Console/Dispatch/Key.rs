//! # Console::Dispatch::Key: Key category router
//!
//! ## Contract
//!
//! - Declares the `Key` categories `Lookup` (key rows, key lookup,
//!   evaluation, queries and corpus export), `Analysis` (replay, replayturns,
//!   diff, diagnostics and checks); each category router declares its
//!   children from `Key/<Child>.rs`.
//! - Public re-export contract: `pub use Lookup::*;`, `pub use Analysis::*;`
//!   preserve every old path `Key::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Lookup;

pub mod Analysis;

pub use Lookup::*;

pub use Analysis::*;
