//! # Test::Knowledge::ExtractorEnvironment::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Land`, `LandRoot`, `Pinned`, `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Land.rs"]
pub mod Land;

#[path = "Support/LandRoot.rs"]
pub mod LandRoot;

#[path = "Support/Pinned.rs"]
pub mod Pinned;

#[path = "Support/Root.rs"]
pub mod Root;
