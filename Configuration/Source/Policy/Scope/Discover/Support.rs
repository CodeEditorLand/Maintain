//! # Policy::Scope::Discover::Support: private helpers for manifest discovery
//!
//! ## Contract
//!
//! - Declares the private `Path` and `Walk` categories that clean and match
//!   paths and classify the manifests the walk reaches.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Path;

pub(super) mod Walk;
