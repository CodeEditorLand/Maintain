//! # Test::GenerationRegistry::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Ledger`, `RepoRoot`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Ledger.rs"]
pub mod Ledger;

#[path = "Support/RepoRoot.rs"]
pub mod RepoRoot;
