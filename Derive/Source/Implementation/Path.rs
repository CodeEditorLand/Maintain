//! # Derive::Implementation::Path: the implementation ledger source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `Cocoon`, `Common`, `Maintain`, `Mountain`,
//!   `Rest`, `Routes`, `Water`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Path/Cocoon.rs"]
pub mod Cocoon;

#[path = "Path/Common.rs"]
pub mod Common;

#[path = "Path/Maintain.rs"]
pub mod Maintain;

#[path = "Path/Mountain.rs"]
pub mod Mountain;

#[path = "Path/Rest.rs"]
pub mod Rest;

#[path = "Path/Routes.rs"]
pub mod Routes;

#[path = "Path/Water.rs"]
pub mod Water;
