//! # Run::Setup::Profile::Resolve: resolve a run profile by name and layer
//!
//! ## Contract
//!
//! - `Schema index`: declares `Alias` (the alias resolution), `Default` (the
//!   default profile name), `Environment` (a profile from the environment)
//!   and `Load` (the profile loader).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Alias;

pub mod Default;

pub mod Environment;

pub mod Load;
