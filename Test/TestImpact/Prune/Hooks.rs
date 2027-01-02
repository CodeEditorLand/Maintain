//! # Test::TestImpact::Prune::Hooks: cross-owner invalidate and prune hook cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Gate_Cached_Selected_Names_Clears_Stale_Last_Prune_When_Prune_Owned_Skips`,
//!   `Generic_Prune_Excludes_Gate_And_Validate_Owned_Namespaces`,
//!   `Pipeline_Prune_Verification_And_Deferred_Stages_Hooks`,
//!   `Provenance_Prune_Outcomes_Single_Pass_And_Clear_Last_Prune_Preserves_Pending`,
//!   `Watch_Invalidate_Changed_Evicts_Cross_Owner_And_Prunes_Verification_Cache`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Hooks/Gate_Cached_Selected_Names_Clears_Stale_Last_Prune_When_Prune_Owned_Skips.rs"]
pub mod Gate_Cached_Selected_Names_Clears_Stale_Last_Prune_When_Prune_Owned_Skips;

#[path = "Hooks/Generic_Prune_Excludes_Gate_And_Validate_Owned_Namespaces.rs"]
pub mod Generic_Prune_Excludes_Gate_And_Validate_Owned_Namespaces;

#[path = "Hooks/Pipeline_Prune_Verification_And_Deferred_Stages_Hooks.rs"]
pub mod Pipeline_Prune_Verification_And_Deferred_Stages_Hooks;

#[path = "Hooks/Provenance_Prune_Outcomes_Single_Pass_And_Clear_Last_Prune_Preserves_Pending.rs"]
pub mod Provenance_Prune_Outcomes_Single_Pass_And_Clear_Last_Prune_Preserves_Pending;

#[path = "Hooks/Watch_Invalidate_Changed_Evicts_Cross_Owner_And_Prunes_Verification_Cache.rs"]
pub mod Watch_Invalidate_Changed_Evicts_Cross_Owner_And_Prunes_Verification_Cache;
