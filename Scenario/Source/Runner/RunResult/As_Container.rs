//! # Scenario::Runner::RunResult::As_Container: wrap a run result as one canonical Container row
//!
//! ## Contract
//!
//! - `Method`: Wraps this Run_Result row as one canonical Container row
//!   (`ScenarioRun_Result`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::RunResult`; the parent module owns the
//!   shared contract.

impl Struct {
	/// Wraps this Run_Result row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			String::from("ScenarioRun_Result"),
			self.clone(),
		)
	}
}

use super::{Struct, Type};
