//! # Test::Reverse::Config: Config cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `PolicyPath`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Config/PolicyPath.rs"]
pub mod PolicyPath;
