//! # Test::Export::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Context`, `DispatchContext`, `Environment`, `PackageRefusal`, `Planned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Context;

pub mod DispatchContext;

pub mod Environment;

pub mod PackageRefusal;

pub mod Planned;
