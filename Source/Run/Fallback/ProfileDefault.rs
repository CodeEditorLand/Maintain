
//! # Run::Fallback::ProfileDefault: the default profile
//!
//! ## What this is
//!
//! The profile a run resolves when neither `--Profile` nor `RUN_PROFILE`
//! names one.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The profile a run falls back to.
pub const Const:&str = "debug";
