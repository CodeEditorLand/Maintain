//! # Test::VerifyCacheGc::Bypass: bypass scope and pool-worker inheritance cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Bypass_Scope_Inherit_Carries_Bypass_Into_Pool_Workers`,
//!   `Bypass_Scope_Inherit_Disables_Probe_And_Record_On_Pool_Workers`,
//!   `Prune_And_Invalidate_Are_NoOp_Under_Bypass_Scope_With_Pending_Preserved`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Bypass/Bypass_Scope_Inherit_Carries_Bypass_Into_Pool_Workers.rs"]
pub mod Bypass_Scope_Inherit_Carries_Bypass_Into_Pool_Workers;

#[path = "Bypass/Bypass_Scope_Inherit_Disables_Probe_And_Record_On_Pool_Workers.rs"]
pub mod Bypass_Scope_Inherit_Disables_Probe_And_Record_On_Pool_Workers;

#[path = "Bypass/Prune_And_Invalidate_Are_NoOp_Under_Bypass_Scope_With_Pending_Preserved.rs"]
pub mod Prune_And_Invalidate_Are_NoOp_Under_Bypass_Scope_With_Pending_Preserved;
