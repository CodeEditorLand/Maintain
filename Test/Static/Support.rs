//! # Test::Static::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fixture`, `Seed`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Seed.rs"]
pub mod Seed;
