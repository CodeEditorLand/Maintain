//! # Test::Watch::Support: shared watch fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Gate_Plan`, `Repo_Root`, `Temp_Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Gate_Plan.rs"]
pub mod Gate_Plan;

#[path = "Support/Repo_Root.rs"]
pub mod Repo_Root;

#[path = "Support/Temp_Root.rs"]
pub mod Temp_Root;
