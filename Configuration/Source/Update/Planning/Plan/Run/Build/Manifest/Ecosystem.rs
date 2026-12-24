//! # Update::Planning::Plan::Run::Build::Manifest::Ecosystem: Ecosystem leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `NPMWrites`, `Python`, `Verify`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod NPMWrites;

pub mod Python;

pub mod Verify;
