//! # Test::GenerationRegistry::Gate: Gate cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `GateWiresGenerationChecks`,
//!   `SpliceScanIsExplicitlyAllowlisted`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Gate/GateWiresGenerationChecks.rs"]
pub mod GateWiresGenerationChecks;

#[path = "Gate/SpliceScanIsExplicitlyAllowlisted.rs"]
pub mod SpliceScanIsExplicitlyAllowlisted;
