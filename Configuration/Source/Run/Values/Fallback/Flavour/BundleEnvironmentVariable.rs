//! # Run::Values::Fallback::Flavour::BundleEnvironmentVariable: the bundle flavour switch
//!
//! ## Contract
//!
//! - `Const`: `"Bundle"`, the variable enabling the bundle flavour.
//!
//! ## Limits
//!
//! - Does not read or validate the variable; callers read the literal.

/// The variable enabling the bundle flavour.
pub const Const:&str = "Bundle";
