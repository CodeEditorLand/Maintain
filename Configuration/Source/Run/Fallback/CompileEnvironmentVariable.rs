//! # Run::Fallback::CompileEnvironmentVariable: the compile flavour switch
//!
//! ## What this is
//!
//! The variable that turns on the compile flavour of a run.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The variable enabling the compile flavour.
pub const Const:&str = "Compile";
