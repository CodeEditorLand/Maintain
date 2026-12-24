//! # Console::Dispatch::Row: Row category router
//!
//! ## Contract
//!
//! - Declares the `Row` categories `SessionRows` (sessions, session, turns
//!   and reference), `FactRows` (factkinds, mined, candidates, candidate,
//!   tools and tool); each category router declares its children from
//!   `Row/<Child>.rs`.
//! - Public re-export contract: `pub use SessionRows::*;`, `pub use
//!   FactRows::*;` preserve every old path `Row::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod SessionRows;

pub mod FactRows;

pub use SessionRows::*;

pub use FactRows::*;
