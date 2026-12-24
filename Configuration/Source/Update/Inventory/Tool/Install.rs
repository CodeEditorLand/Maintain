//! # Update::Inventory::Tool::Install: Install leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Install`, `Launch`, `Platform`, `Preset`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Install;

pub mod Launch;

pub mod Platform;

pub mod Preset;
