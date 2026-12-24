//! # Run::Values::Fallback::Flavour::CompileEnvironmentVariable: the compile flavour switch
//!
//! ## Contract
//!
//! - `Const`: `"Compile"`, the variable enabling the compile flavour.
//!
//! ## Limits
//!
//! - Does not read or validate the variable; callers read the literal.

/// The variable enabling the compile flavour.
pub const Const:&str = "Compile";
