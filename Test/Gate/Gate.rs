//! # Test::Gate::Gate: Gate cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `EffectClaimsGateCreatesTemporaryStore`,
//!   `MissingEffectClaimsFactIsRefused`, `Profile_Invariants`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Gate/EffectClaimsGateCreatesTemporaryStore.rs"]
pub mod EffectClaimsGateCreatesTemporaryStore;

#[path = "Gate/MissingEffectClaimsFactIsRefused.rs"]
pub mod MissingEffectClaimsFactIsRefused;

#[path = "Gate/Profile_Invariants.rs"]
pub mod Profile_Invariants;
