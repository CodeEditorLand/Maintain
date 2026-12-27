//! # Test::Gate::Gate: Gate cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Gate_Checks_All_Pass`,
//!   `MissingEffectClaimsFactIsRefused`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Gate/Gate_Checks_All_Pass.rs"]
pub mod Gate_Checks_All_Pass;

#[path = "Gate/MissingEffectClaimsFactIsRefused.rs"]
pub mod MissingEffectClaimsFactIsRefused;

#[path = "Gate/Profile_Invariants.rs"]
pub mod Profile_Invariants;
