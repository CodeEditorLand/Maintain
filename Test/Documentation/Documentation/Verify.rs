//! # Test::Documentation::Documentation::Verify: Verify cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `VerifyCachesCurrentOutcomes`,
//!   `VerifyFullBypassesCache`, `VerifyRefusesAStalePolicy`,
//!   `VerifyPoolInheritsBypass`, `VerifyRefusesAStaleTree`.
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

#[path = "Verify/VerifyPoolInheritsBypass.rs"]
pub mod VerifyPoolInheritsBypass;

#[path = "Verify/VerifyRefusesAStaleTree.rs"]
pub mod VerifyRefusesAStaleTree;
