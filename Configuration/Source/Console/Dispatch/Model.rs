//! # Console::Dispatch::Model: Model category router
//!
//! ## Contract
//!
//! - Declares the `Model` categories `Inspect` (walk, holes, selection,
//!   references and family descriptors), `Compose` (compositions, derived
//!   families, substitutions and decisions); each category router declares
//!   its children from `Model/<Child>.rs`.
//! - Public re-export contract: `pub use Inspect::*;`, `pub use Compose::*;`
//!   preserve every old path `Model::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Inspect;

pub mod Compose;

pub use Inspect::*;

pub use Compose::*;
