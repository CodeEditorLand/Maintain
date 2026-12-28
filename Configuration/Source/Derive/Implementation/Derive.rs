//! # Derive::Implementation::Derive: the implementation ledger derivation
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Render`, `Write`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Derive/Fn.rs"]
pub mod Fn;

#[path = "Derive/Render.rs"]
pub mod Render;

#[path = "Derive/Rows.rs"]
pub mod Rows;

#[path = "Derive/Write.rs"]
pub mod Write;

#[cfg(test)]
#[path = "Derive/Test.rs"]
mod Test;
