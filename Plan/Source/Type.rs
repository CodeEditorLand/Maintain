//! # Plan::Type: a frozen resolution
//!
//! ## Contract
//!
//! - `PlanPlanRow`: a frozen resolution: `Schema`, `Variant`, `Inputs` and
//!   `Selection`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` builds it and `Check::Fn` reads it.

/// A frozen resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanPlanRow {

	/// The schema this plan declares.
	pub Schema: String,

	/// The plan variant.
	pub Variant: String,

	/// The inputs the resolution read.
	pub Inputs: Vec<Input::PlanInputRow>,

	/// The subjects selected.
	pub Selection: Vec<Selection::PlanSelection>,
}

/// Validates a frozen resolution: schema, variant and ordered unique selection
/// keys.
pub fn Validate_Plan(Body: &PlanPlanRow) -> Result<(), String> {

	if Body.Schema.trim().is_empty() || Body.Variant.trim().is_empty() {
		return Err(String::from("plan: Schema and Variant are required"));
	}

	for Window in Body.Selection.windows(2) {
		if Window[0].ID >= Window[1].ID {
			return Err(format!(
				"plan: Selection must be ordered by unique ID at `{}`",

				Window[1].ID
			));
		}
	}

	Ok(())
}

// Canonical plan Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	PlanKind,

	"Plan",

	PlanPlanRow,

	Columns = ["Schema", "Variant", "Inputs", "Selection"],

	Validate = Validate_Plan
);

/// Canonical Container row for one frozen resolution.
pub type PlanContainer = Carrier::Row<PlanKind>;

impl PlanPlanRow {

	/// Wraps this frozen resolution as one canonical Container row.
	pub fn As_Container(&self) -> PlanContainer {
		PlanContainer::From_Body(format!("Plan:{}", self.Variant), self.clone())
	}
}

use serde::{Deserialize, Serialize};

use super::{Input, Selection};
