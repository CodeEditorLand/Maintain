//! # Run::Lifecycle::Process: the development process
//!
//! ## Contract
//!
//! - `Schema index:` declares the development process: `Orchestrate` (the run
//!   orchestration) and `Shutdown` (the stop line).
//! - `MUST NOT` define a process step at this level; the two children own the
//!   run and the stop (mechanism: this file contains only module declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Orchestrate` owns the run and
//!   `Shutdown` owns the stop line.
//!
//! Schema index: `Process` declares the development process.

pub mod Orchestrate;

pub mod Shutdown;
