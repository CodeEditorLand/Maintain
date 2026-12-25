//! # Runtime: the error type, the process seam and the root resolver
//!
//! ## Contract
//!
//! - `Schema index:` declares the runtime surface: `Command` (the process
//!   seam), `Error` (the failure enum and `Result::Type`), `Pool` (the parallel
//!   executors), `Report` (the record vocabulary and printing helpers), `Root`
//!   (the Land root resolver), `Project` (the generated-file write), `Shell`
//!   (the POSIX shell and child `PATH` resolver) and `Walk` (the directory
//!   walk).
//! - `MUST NOT` define a runtime value at this level; each child owns its own
//!   contract (mechanism: this file contains only module declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//! - Does not enforce a single spawn site:
//!   `Run::Lifecycle::Process::Orchestrate` starts the development child
//!   directly with `std::process::Command`.
//!
//! Schema index: `Runtime` declares the runtime modules and owns no
//! definition.

pub mod Command;

pub mod Error;

pub mod Pool;

pub mod Report;

pub mod Root;

pub mod Project;

pub mod Shell;

pub mod Walk;
