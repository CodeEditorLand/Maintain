//! # Test::Documentation::Documentation::Run: Run cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `RunCliAcceptsFullRelease`,
//!   `RunVerifySelectsFull`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Run/RunVerifySelectsFull.rs"]
pub mod RunVerifySelectsFull;

#[path = "Run/RunCliAcceptsFullRelease.rs"]
pub mod RunCliAcceptsFullRelease;
