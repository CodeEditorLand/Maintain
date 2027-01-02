//! # Test::Performance::Metrics::Emit: metrics emit verification and pipeline bypass cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Emit_Verification_Release_Clears_Stale_Prune_And_Preserves_Pipeline`,
//!   `Metrics_Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_Snapshots`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Emit/Emit_Verification_Release_Clears_Stale_Prune_And_Preserves_Pipeline.rs"]
pub mod Emit_Verification_Release_Clears_Stale_Prune_And_Preserves_Pipeline;

#[path = "Emit/Metrics_Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_Snapshots.rs"]
pub mod Metrics_Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_Snapshots;
