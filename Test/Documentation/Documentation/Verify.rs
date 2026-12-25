//! # Test::Documentation::Documentation::Verify: Verify cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `VerifyRefusesAStalePolicy`,
//!   `VerifyRefusesAStaleTree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Verify/VerifyRefusesAStalePolicy.rs"]
pub mod VerifyRefusesAStalePolicy;

#[path = "Verify/VerifyRefusesAStaleTree.rs"]
pub mod VerifyRefusesAStaleTree;
