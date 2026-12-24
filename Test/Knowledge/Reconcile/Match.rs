//! # Test::Knowledge::Reconcile::Match: Match cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Disagreeing`, `FailedReceipt`, `Matching`, `SupersededAttempt`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Disagreeing;

pub mod FailedReceipt;

pub mod Matching;

pub mod SupersededAttempt;
