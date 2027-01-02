//! # Scenario::Runner::Context::As_Container: wrap a context as one canonical Container row
//!
//! ## Contract
//!
//! - `Method`: Wraps this Context row as one canonical Container row
//!   (`ScenarioContext:<DryRun>`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Context`; the parent module owns the shared
//!   contract.

impl Struct {
	/// Wraps this Context row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ScenarioContext:{}", self.DryRun),
			self.clone(),
		)
	}
}

use super::{Struct, Type};
