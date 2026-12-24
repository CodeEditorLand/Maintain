//! # Test::DTOManifest::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `MountainSites`, `RepoRoot`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/MountainSites.rs"]
pub mod MountainSites;

#[path = "Support/RepoRoot.rs"]
pub mod RepoRoot;
