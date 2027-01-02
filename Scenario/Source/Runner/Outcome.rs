//! # Scenario::Runner::Outcome: one step outcome before the scenario expectation is applied
//!
//! ## Contract
//!
//! - `Struct`: one step outcome before the scenario expectation is applied:
//!   `Status`, `Detail` and `Error`.
//! - `Pass`, `Fail`, `Error` and `Skip` construct the four outcome shapes.
//!
//! ## Limits
//!
//! - Plain data; `Runner::Entry::Run_Steps::Fn` applies the scenario
//!   expectation.
//!
//! Schema index: this file declares its children and owns `Struct`.

pub mod Error;

pub mod Fail;

pub mod Pass;

pub mod Skip;

/// One step outcome before the scenario expectation is applied.
pub(in crate::Runner) struct Struct {
	pub(in crate::Runner) Status: Status,

	pub(in crate::Runner) Detail: Option<String>,

	pub(in crate::Runner) Error: Option<String>,
}

use crate::Model::Status;
