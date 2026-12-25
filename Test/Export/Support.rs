//! # Test::Export::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Context`, `DispatchContext`, `Environment`,
//!   `PackageRefusal`, `Planned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Context.rs"]
pub mod Context;

#[path = "Support/DispatchContext.rs"]
pub mod DispatchContext;

#[path = "Support/Environment.rs"]
pub mod Environment;

#[path = "Support/PackageRefusal.rs"]
pub mod PackageRefusal;

#[path = "Support/Planned.rs"]
pub mod Planned;
