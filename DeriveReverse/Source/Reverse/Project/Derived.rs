//! # DeriveReverse::Reverse::Project::Derived: the reverse derivation outcome
//!
//! ## Contract
//!
//! - `Struct`: the reverse derivation outcome: the emitted route rows plus the
//!   ExtHost protocol projection selected from the same Rest fact rows.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

#[path = "Derived/Struct.rs"]
pub mod Struct;
