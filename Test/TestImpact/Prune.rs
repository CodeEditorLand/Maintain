//! # Test::TestImpact::Prune: test cache, maintenance and cross-owner prune cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Hooks`, `Maintenance`, `TestCache`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Prune/TestCache.rs"]
pub mod TestCache;

#[path = "Prune/Maintenance.rs"]
pub mod Maintenance;

#[path = "Prune/Hooks.rs"]
pub mod Hooks;
