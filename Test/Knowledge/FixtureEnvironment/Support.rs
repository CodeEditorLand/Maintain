//! # Test::Knowledge::FixtureEnvironment::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Source`, `Store`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Source.rs"]
pub mod Source;

#[path = "Support/Store.rs"]
pub mod Store;
