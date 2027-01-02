//! # Scenario::Runner::Context::Runs_Directory: the runs root of the production-parity lane
//!
//! ## Contract
//!
//! - `Method`: The runs root of the production-parity lane (`runs_directory`
//!   override or `<Run_Root>/production-parity/runs`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Context`; the parent module owns the shared
//!   contract.

impl Struct {
	/// The runs root of the production-parity lane.
	pub fn Runs_Directory(&self) -> PathBuf {
		self.Overrides.get("runs_directory").map(PathBuf::from).unwrap_or_else(
			|| self.Run_Root.join("production-parity").join("runs"),
		)
	}
}

use std::path::PathBuf;

use super::Struct;
