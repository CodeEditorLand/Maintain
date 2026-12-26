//! # Console::Dispatch::Journal: Journal category router
//!
//! ## Contract
//!
//! - Declares the `Journal` categories `Records` (statefamilies, events, plans,
//!   changes and receipts), `Flow` (requirement, rounds, explore, dispatch and
//!   watch); each category router declares its children from
//!   `Journal/<Child>.rs`.
//! - Public re-export contract: `pub use Records::*;`, `pub use Flow::*;`
//!   preserve every old path `Journal::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Records;

pub mod Flow;

pub use Records::*;

pub use Flow::*;
