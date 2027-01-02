//! # Test::StageCache::Support::StateAuthority: StateAuthority fixture helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `StateAuthority_Section`, `Prepare_StateAuthority_Root`, `MainThread_Row`, `StateAuthority_Row`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "StateAuthority/StateAuthority_Section.rs"]
pub mod StateAuthority_Section;

#[path = "StateAuthority/Prepare_StateAuthority_Root.rs"]
pub mod Prepare_StateAuthority_Root;

#[path = "StateAuthority/MainThread_Row.rs"]
pub mod MainThread_Row;

#[path = "StateAuthority/StateAuthority_Row.rs"]
pub mod StateAuthority_Row;
