//! # Test::StageCache::Support: shared stage-cache test helpers
//!
//! ## Contract
//!
`Common`, `StateAuthority`, `Manual`
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Common.rs"]
pub mod Common;

#[path = "Support/StateAuthority.rs"]
pub mod StateAuthority;


#[path = "Support/Manual.rs"]
pub mod Manual;
