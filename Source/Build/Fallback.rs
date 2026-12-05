
//! # Build::Fallback: the values a build falls back to
//!
//! ## What this is
//!
//! The three defaults a build uses when neither a flag nor an environment
//! variable states one: the project directory, the base name, and the bundle
//! identifier prefix.
//!
//! ## Why it exists
//!
//! The defaults decide the generated product name, so they are a contract
//! rather than a convenience: a wrapper that omits `--Directory` still
//! builds `Element/Mountain` under the name `Mountain` with the prefix
//! `land.editor.binary`. One owner means the three cannot drift apart.
//!
//! ## What it refuses
//!
//! - A second default: each value is stated once.
//! - A derived name: the value is the file name, the export is `Const`.
//! - A silent change: these strings are the shipped fallbacks.

/// The project directory a build falls back to.
pub const Const:&str = "Element/Mountain";

pub mod Name;
pub mod Prefix;
