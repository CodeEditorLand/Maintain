//! # Run::Fallback: the values a run falls back to
//!
//! ## Contract
//!
//! - `Const`: `"."`, the working directory a run falls back to.
//! - `MUST NOT` derive any name from a file name; each child exports its
//!   literal as `Const`.
//! - `MUST` keep every fallback and variable name as its shipped literal.
//!
//! ## Limits
//!
//! - Does not resolve `Const` against the current directory; it is the literal
//!   fallback only.
//! - Each child module owns its own value.

/// The working directory a run falls back to.
pub const Const:&str = ".";

pub mod BundleEnvironmentVariable;

pub mod CleanEnvironmentVariable;

pub mod CompileEnvironmentVariable;

pub mod ConfigFile;

pub mod DebugEnvironmentVariable;

pub mod DefaultDevServerPort;

pub mod DefaultLiveReloadPort;

pub mod HotReloadEnvironmentVariable;

pub mod LogFile;

pub mod ProfileDefault;

pub mod WatchEnvironmentVariable;

pub mod WorkbenchDelimiter;
