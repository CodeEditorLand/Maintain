//! # Update::Inventory::Tool::Inventory: Inventory leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Empty`, `Inspect`, `Load`, `Read`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Empty;

pub mod Inspect;

pub mod Load;

pub mod Read;
