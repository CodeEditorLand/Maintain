//! # Update::Execution::Apply::Carry: Carry leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Report`, `Run`, `Tail`, `Write`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Report;

pub mod Run;

pub mod Tail;

pub mod Write;
