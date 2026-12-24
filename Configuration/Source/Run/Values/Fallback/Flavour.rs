//! # Run::Values::Fallback::Flavour: the bundle flavour switches
//!
//! ## Contract
//!
//! - `Schema index`: declares `BundleEnvironmentVariable`,
//!   `CleanEnvironmentVariable` and `CompileEnvironmentVariable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod BundleEnvironmentVariable;

pub mod CleanEnvironmentVariable;

pub mod CompileEnvironmentVariable;
