//! # Test::StageCache::Support: shared stage-cache test helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Common`, `StateAuthority`, `Implementation`, `Manual`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Common.rs"]
pub mod Common;

#[path = "Support/StateAuthority.rs"]
pub mod StateAuthority;

#[path = "Support/Implementation.rs"]
pub mod Implementation;

#[path = "Support/Manual.rs"]
pub mod Manual;
