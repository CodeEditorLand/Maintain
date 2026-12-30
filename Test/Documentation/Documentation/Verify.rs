//! # Test::Documentation::Documentation::Verify: Verify cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `VerifyCachesCurrentOutcomes`,
//!   `VerifyFullBypassesCache`, `VerifyRefusesAStalePolicy`,
//!   `VerifyRefusesAStaleTree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Verify/VerifyRefusesAStalePolicy.rs"]
pub mod VerifyRefusesAStalePolicy;

#[path = "Verify/VerifyCachesCurrentOutcomes.rs"]
pub mod VerifyCachesCurrentOutcomes;

#[path = "Verify/VerifyFullBypassesCache.rs"]
pub mod VerifyFullBypassesCache;

#[path = "Verify/VerifyRefusesAStaleTree.rs"]
pub mod VerifyRefusesAStaleTree;
