//! # Run::Values::Fallback::Switch::ProfileDefault: the default profile
//!
//! ## Contract
//!
//! - `Const`: `"debug"`, the profile a run resolves when neither `--Profile`
//!   nor `RUN_PROFILE` names one.
//!
//! ## Limits
//!
//! - Does not check that the profile exists in the configuration.

/// The profile a run falls back to.
pub const Const:&str = "debug";
