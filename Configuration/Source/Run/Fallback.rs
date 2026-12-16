//! # Run::Fallback: the values a run falls back to
//!
//! ## What this is
//!
//! The defaults and the variable names a run reads when neither a flag nor
//! the caller states one: the working directory, the profile, the
//! live-reload port, the configuration file, the log file, the workbench
//! delimiter, and every environment variable the run names.
//!
//! ## Why it exists
//!
//! A run is driven by variables, and a variable name is a contract: a
//! wrapper sets `HOT_RELOAD`, not a renamed copy of it. One file per value
//! means the name and the default are stated once, and a reader of a call
//! site sees the literal it resolves to.
//!
//! ## What it refuses
//!
//! - A second default: each value is stated once.
//! - A derived name: the value is the file name, the export is `Const`.
//! - A silent change: these strings are the shipped fallbacks.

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
