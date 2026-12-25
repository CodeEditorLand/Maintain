//! # Test::Gate::Committed: Committed cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `EffectClaimsCommittedFileMatchesFreshReflection`,
//!   `TrackModelCommittedFileMatchesFreshDerivation`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Committed/EffectClaimsCommittedFileMatchesFreshReflection.rs"]
pub mod EffectClaimsCommittedFileMatchesFreshReflection;

#[path = "Committed/TrackModelCommittedFileMatchesFreshDerivation.rs"]
pub mod TrackModelCommittedFileMatchesFreshDerivation;
