//! # Build::Contract::Fallback: the values a build falls back to
//!
//! ## Contract
//!
//! - `Const: &str = "Element/Mountain"`: the project directory a build falls
//!   back to when neither `--Directory` nor `MOUNTAIN_DIR` states one.
//! - Declares the `Name` and `Prefix` child defaults.
//! - `MUST` each default value is stated once and keeps its shipped literal.
//!
//! ## Limits
//!
//! - Declaration and root default only; `Name` and `Prefix` own the other two
//!   values and the argument parser owns their use.

/// The project directory a build falls back to.
pub const Const:&str = "Element/Mountain";

pub mod Name;

pub mod Prefix;
