//! # Test::Knowledge::ExtractorEnvironment::Runtime: Runtime cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Runtime_Pinned_Cache`,
//!   `Runtime_Synthetic_Cache_Rows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Runtime/Runtime_Pinned_Cache.rs"]
pub mod Runtime_Pinned_Cache;

#[path = "Runtime/Runtime_Synthetic_Cache_Rows.rs"]
pub mod Runtime_Synthetic_Cache_Rows;
