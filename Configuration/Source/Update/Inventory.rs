//! # Update::Inventory: the tooling the update pass needs and its checks
//!
//! ## Contract
//!
//! - `Schema index`: declares `Require` (the tooling the update pass cannot
//!   work without), `Tool` (probe the inventory and install what is absent)
//!   and `Verify` (run the policy's resolution check).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Require;

pub mod Tool;

pub mod Verify;
