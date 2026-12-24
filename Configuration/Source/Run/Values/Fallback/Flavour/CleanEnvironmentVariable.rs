//! # Run::Values::Fallback::Flavour::CleanEnvironmentVariable: the clean flavour switch
//!
//! ## Contract
//!
//! - `Const`: `"Clean"`, the variable enabling the clean flavour.
//!
//! ## Limits
//!
//! - Does not read or validate the variable; callers read the literal.

/// The variable enabling the clean flavour.
pub const Const:&str = "Clean";
