//! # Test::Gate::Committed: Committed cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `EffectClaimsCommittedFileMatchesFreshReflection`, `TrackModelCommittedFileMatchesFreshDerivation`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod EffectClaimsCommittedFileMatchesFreshReflection;

pub mod TrackModelCommittedFileMatchesFreshDerivation;
