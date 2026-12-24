//! # Test::Knowledge::FixtureEnvironment::Baseline: Baseline cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Baseline`, `Digests_Match`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Baseline/Baseline.rs"]
pub mod Baseline;

#[path = "Baseline/Digests_Match.rs"]
pub mod Digests_Match;
