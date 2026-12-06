//! # Run::Fallback::DebugEnvironmentVariable: the debug switch
//!
//! ## What this is
//!
//! The variable that marks a run as a debug run, and so selects the debug
//! development command.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The variable enabling debug mode.
pub const Const:&str = "Debug";
