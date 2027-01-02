//! # Test::TestImpact::Bypass::Scope: no-op prune, hook and run behavior under bypass scope
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Impact_Run_With_Selected_Plan_Under_Bypass_Runs_Uncached_And_Does_Not_Record`,
//!   `Invalidate_Hooks_Are_NoOp_Under_Bypass_Scope`,
//!   `Provenance_Prune_Outcomes_Is_NoOp_Under_Bypass_Scope`,
//!   `Prune_And_Prune_Maintenance_Except_Are_NoOp_Under_Bypass_Scope`,
//!   `Watch_Bypass_Plans_Skip_Verification_Maintenance_And_Cached_Plans_Run_Once`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Scope/Impact_Run_With_Selected_Plan_Under_Bypass_Runs_Uncached_And_Does_Not_Record.rs"]
pub mod Impact_Run_With_Selected_Plan_Under_Bypass_Runs_Uncached_And_Does_Not_Record;

#[path = "Scope/Invalidate_Hooks_Are_NoOp_Under_Bypass_Scope.rs"]
pub mod Invalidate_Hooks_Are_NoOp_Under_Bypass_Scope;

#[path = "Scope/Provenance_Prune_Outcomes_Is_NoOp_Under_Bypass_Scope.rs"]
pub mod Provenance_Prune_Outcomes_Is_NoOp_Under_Bypass_Scope;

#[path = "Scope/Prune_And_Prune_Maintenance_Except_Are_NoOp_Under_Bypass_Scope.rs"]
pub mod Prune_And_Prune_Maintenance_Except_Are_NoOp_Under_Bypass_Scope;

#[path = "Scope/Watch_Bypass_Plans_Skip_Verification_Maintenance_And_Cached_Plans_Run_Once.rs"]
pub mod Watch_Bypass_Plans_Skip_Verification_Maintenance_And_Cached_Plans_Run_Once;
