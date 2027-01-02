//! # Test::TestImpact::Bypass::Emit: emit wrappers clearing sample prune under bypass
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_In_Top_Level_And_Row`,
//!   `Emit_Process_Bypass_Clears_Sample_Prune_Without_Mutating_Snapshot`,
//!   `Emit_Verification_Bypass_Wrappers_Clear_Sample_Prune_Without_Mutating_Snapshot`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Emit/Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_In_Top_Level_And_Row.rs"]
pub mod Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_In_Top_Level_And_Row;

#[path = "Emit/Emit_Process_Bypass_Clears_Sample_Prune_Without_Mutating_Snapshot.rs"]
pub mod Emit_Process_Bypass_Clears_Sample_Prune_Without_Mutating_Snapshot;

#[path = "Emit/Emit_Verification_Bypass_Wrappers_Clear_Sample_Prune_Without_Mutating_Snapshot.rs"]
pub mod Emit_Verification_Bypass_Wrappers_Clear_Sample_Prune_Without_Mutating_Snapshot;
