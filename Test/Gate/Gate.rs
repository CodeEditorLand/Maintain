//! # Test::Gate::Gate: Gate cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `EffectClaimsGateCreatesTemporaryStore`,
//!   `Incremental`, `MissingEffectClaimsFactIsRefused`, `Profile_Invariants`,
//!   `Variant_Coverage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Gate/Incremental.rs"]
pub mod Incremental;

#[path = "Gate/Profile_Invariants.rs"]
pub mod Profile_Invariants;

#[path = "Gate/Variant_Coverage.rs"]
pub mod Variant_Coverage;
