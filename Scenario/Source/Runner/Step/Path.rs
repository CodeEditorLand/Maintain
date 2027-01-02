//! # Scenario::Runner::Step::Path: run-scoped paths and file-name components
//!
//! ## Contract
//!
//! - `Log_Directory::Fn`: the run-scoped log directory under
//!   `<run-root>/scenario-runs/`, created on first use.
//! - `Log_Path::Fn`: resolves one run-scoped log file path: an explicit `Key`
//!   argument (absolute or relative to the log directory) or
//!   `<directory>/<prefix>.<suffix>`.
//! - `Run_Directory::Fn`: the planned run directory derived from the report
//!   timestamp.
//! - `Sanitize_File_Name::Fn`: sanitizes one log file name component.
//!
//! ## Limits
//!
//! - Resolves paths only; directory creation happens only in `Log_Directory`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Log_Directory;

pub mod Log_Path;

pub mod Run_Directory;

pub mod Sanitize_File_Name;
