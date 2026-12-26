//! # Console::Dispatch::Reduce: Reduce category router
//!
//! ## Contract
//!
//! - Declares the `Reduce` categories `Registry` (reduction rows, reductions,
//!   reducers, reduce, feature and features), `Gates` (cascade, check, gate and
//!   derive); each category router declares its children from
//!   `Reduce/<Child>.rs`.
//! - Public re-export contract: `pub use Registry::*;`, `pub use Gates::*;`
//!   preserve every old path `Reduce::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Registry;

pub mod Gates;

pub use Registry::*;

pub use Gates::*;
