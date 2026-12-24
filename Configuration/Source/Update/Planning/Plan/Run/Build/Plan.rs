//! # Update::Planning::Plan::Run::Build::Plan: Plan leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Ncu`, `Refresh`, `Rewrite`, `Upgrade`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Ncu;

pub mod Refresh;

pub mod Rewrite;

pub mod Upgrade;
