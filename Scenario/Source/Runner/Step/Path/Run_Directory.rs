//! # Scenario::Runner::Step::Path::Run_Directory: The planned run directory derived from the report timestamp.
//!
//! ## Contract
//!
//! - `Fn`: The planned run directory derived from the report timestamp.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Path`; the parent module owns the
//!   shared contract.

/// The planned run directory derived from the report timestamp.
pub(in crate::Runner) fn Fn(State: &State, Context: &Context) -> PathBuf {
	Context.Runs_Directory().join(format!(
		"plan-{}",
		ProductionParity::Timestamp_For_File(&State.Generated_At)
	))
}

use std::path::PathBuf;

use crate::ProductionParity;
use crate::Runner::Context::Struct as Context;
use crate::Runner::State::Struct as State;
