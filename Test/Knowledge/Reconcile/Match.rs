//! # Test::Knowledge::Reconcile::Match: Match cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Disagreeing`, `FailedReceipt`, `Matching`,
//!   `SupersededAttempt`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Match/Disagreeing.rs"]
pub mod Disagreeing;

#[path = "Match/FailedReceipt.rs"]
pub mod FailedReceipt;

#[path = "Match/Matching.rs"]
pub mod Matching;

#[path = "Match/SupersededAttempt.rs"]
pub mod SupersededAttempt;
