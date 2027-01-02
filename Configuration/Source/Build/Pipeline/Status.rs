//! # Build::Pipeline::Status: Status of one DAG stage in a run report.
//!
//! ## Contract
//!
//! - `Enum`: status of one DAG stage in a run report.
//! - `Label` names the stable outcome spelling.
//!
//! ## Limits
//!
//! - Declaration and method children only; each child owns its contract.

/// Status of one DAG stage in a run report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The stage body ran and succeeded.
	Ran,

	/// A current checkpoint skipped the stage body.
	Resumed,

	/// The stage body failed.
	Failed,
}

pub mod Label;
