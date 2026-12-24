//! # Run::Values::Fallback::Switch::DebugEnvironmentVariable: the debug switch
//!
//! ## Contract
//!
//! - `Const`: `"Debug"`, the variable that marks a run as a debug run and
//!   selects the debug development command.
//!
//! ## Limits
//!
//! - Does not read or validate the variable; callers read the literal.

/// The variable enabling debug mode.
pub const Const:&str = "Debug";
