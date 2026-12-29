//! # Runtime: the process seam and the root resolver
//!
//! ## Contract
//!
//! - `Schema index:` declares the runtime surface: `Command` (the process
//!   seam), `Pool` (the parallel executors), `Report` (the record vocabulary
//!   and printing helpers), `Root` (the Land root resolver), `Project` (the
//!   generated-file write), `Shell` (the POSIX shell and child `PATH`
//!   resolver) and `Walk` (the directory walk).
//! - The one error enum and `Result::Type` live in the lower `Generator`
//!   crate's `Generator::Runtime::Error`; every runtime module imports them through
//!   `::Generator::Runtime::Error`.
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

pub mod Pool;

pub mod Report;

pub mod Root;

pub mod Project;

pub mod Shell;

pub mod Walk;
