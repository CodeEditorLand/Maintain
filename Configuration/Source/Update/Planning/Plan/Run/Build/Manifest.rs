//! # Update::Planning::Plan::Run::Build::Manifest: Manifest leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Cargo`, `Ecosystem`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Cargo;

pub mod Ecosystem;
