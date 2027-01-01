//! # Format::Program::TypeScript::Budget: Maximum combined characters of file paths one `prettier` call receives.
//!
//! ## Contract
//!
//! - `Const`: Maximum combined characters of file paths one `prettier` call
//!   receives.
//!
//! ## Limits
//!
//! - One leaf of `Format::Program::TypeScript`; the parent module owns the
//!   shared contract.

/// Maximum combined characters of file paths one `prettier` call receives.
///
/// Leaves headroom under the 8,191-character `cmd.exe` limit for the program
/// path, flags and quoting.
pub const Const: usize = 7000;
