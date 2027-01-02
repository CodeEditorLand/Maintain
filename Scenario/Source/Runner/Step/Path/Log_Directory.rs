//! # Scenario::Runner::Step::Path::Log_Directory: The run-scoped log directory under `<run-root>/scenario-runs/`, created on first use.
//!
//! ## Contract
//!
//! - `Fn`: The run-scoped log directory under `<run-root>/scenario-runs/`,
//!   created on first use.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Path`; the parent module owns the
//!   shared contract.

/// The run-scoped log directory under `<run-root>/scenario-runs/`, created on
/// first use.
pub(in crate::Runner) fn Fn(
	State: &mut State,

	Context: &Context,
) -> Result<PathBuf, String> {
	if let Some(Directory) = &State.Log_Directory {
		return Ok(Directory.clone());
	}

	let Directory = Context.Run_Root.join("scenario-runs").join(format!(
		"run-{}",
		ProductionParity::Timestamp_For_File(&State.Generated_At)
	));

	std::fs::create_dir_all(&Directory).map_err(|Error| {
		format!("scenario log directory {}: {Error}", Directory.display())
	})?;

	State.Log_Directory = Some(Directory.clone());

	Ok(Directory)
}

use std::path::PathBuf;

use crate::ProductionParity;
use crate::Runner::Context::Struct as Context;
use crate::Runner::State::Struct as State;
