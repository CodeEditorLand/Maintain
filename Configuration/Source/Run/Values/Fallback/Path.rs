//! # Run::Values::Fallback::Path: the files and delimiter a run falls back to
//!
//! ## Contract
//!
//! - `Schema index`: declares `ConfigFile` (the configuration file a run
//!   reads), `LogFile` (the run log file) and `WorkbenchDelimiter` (the
//!   workbench delimiter).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ConfigFile;

pub mod LogFile;

pub mod WorkbenchDelimiter;
