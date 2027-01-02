//! # Build::Pipeline::Digest: semantic stage input, owner and output digest
//! helpers
//!
//! ## Contract
//!
//! - `Stage_Digests::Fn`, `Owner_Digest::Fn` and the per-stage input digests
//!   compute checkpoint identity from declared inputs, outputs and owners.
//! - `Normalize_Path::Fn`, `Selector_Matches::Fn`, `Derivation_Selected::Fn`
//!   and `Declared_Output_State::Fn` implement selector and output-state
//!   matching.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Normalize_Path;

pub mod Selector_Matches;

pub mod Derivation_Selected;

pub mod Gate_Row_Inputs_Digest;

pub mod Ledger_Inputs_Digest;

pub mod Declared_Output_State;

pub mod Ledger_Outputs_Digest;

pub mod Combine;

pub mod Codegen_Inputs_Digest;

pub mod Derivations_Inputs_Digest;

pub mod StateAuthority_Inputs_Digest;

pub mod Manual_Inputs_Digest;

pub mod Owner_Digest;

pub mod Stage_Digests;
