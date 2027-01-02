//! # Test::TestImpact::Bypass::Defer: deferred maintenance scope and worker-thread inheritance cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Bypass_Scope_Inherit_Propagates_To_Worker_Threads`,
//!   `Defer_Maintenance_Scope_Is_Thread_Local`,
//!   `Defer_Maintenance_Scope_Nests_And_Restores`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Defer/Bypass_Scope_Inherit_Propagates_To_Worker_Threads.rs"]
pub mod Bypass_Scope_Inherit_Propagates_To_Worker_Threads;

#[path = "Defer/Defer_Maintenance_Scope_Is_Thread_Local.rs"]
pub mod Defer_Maintenance_Scope_Is_Thread_Local;

#[path = "Defer/Defer_Maintenance_Scope_Nests_And_Restores.rs"]
pub mod Defer_Maintenance_Scope_Nests_And_Restores;
