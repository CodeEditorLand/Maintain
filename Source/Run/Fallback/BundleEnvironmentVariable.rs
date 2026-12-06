//! # Run::Fallback::BundleEnvironmentVariable: the bundle flavour switch
//!
//! ## What this is
//!
//! The variable that turns on the bundle flavour of a run.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The variable enabling the bundle flavour.
pub const Const:&str = "Bundle";
