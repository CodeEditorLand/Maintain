//! # Test::Substitute::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Context`, `DispatchContext`, `Planned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Context.rs"]
pub mod Context;

#[path = "Support/DispatchContext.rs"]
pub mod DispatchContext;

#[path = "Support/Planned.rs"]
pub mod Planned;
