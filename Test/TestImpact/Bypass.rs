//! # Test::TestImpact::Bypass: bypass and deferred maintenance scope cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Defer`, `Emit`, `Scope`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Bypass/Defer.rs"]
pub mod Defer;

#[path = "Bypass/Emit.rs"]
pub mod Emit;

#[path = "Bypass/Scope.rs"]
pub mod Scope;
