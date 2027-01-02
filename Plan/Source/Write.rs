//! # Plan::Write: write a plan, canonically ordered
//!
//! ## Contract
//!
//! - `Fn(Path, Variant, Inputs, Selection) -> Result<Type::PlanPlanRow,
//!   Fault::PlanFaultEnum>`: sorts inputs and selection by `ID`, dedups
//!   selection by `ID`, writes pretty JSON plus a trailing newline, and returns
//!   the plan.
//!
//! ## Limits
//!
//! - Does not merge two plans or diff revisions.

/// Write a plan, canonically ordered so two identical resolutions are one file.
///
/// # Errors
///
/// Returns `Fault::PlanFaultEnum::Write` when serialisation or writing the file
/// fails.
pub fn Fn(
	Path: &Path,

	Variant: &str,

	mut Inputs: Vec<Input::PlanInputRow>,

	mut Selection: Vec<Selection::PlanSelection>,
) -> Result<Type::PlanPlanRow, Fault::PlanFaultEnum> {
	Inputs.sort_by(|A, B| A.ID.cmp(&B.ID));

	Selection.sort_by(|A, B| A.ID.cmp(&B.ID));

	Selection.dedup_by(|A, B| A.ID == B.ID);

	let Plan = Type::PlanPlanRow {
		Inputs,

		Schema: Schema::Const.to_string(),

		Selection,

		Variant: Variant.to_string(),
	};

	let Rendered = Hosted::Line::End::Fn(
		&serde_json::to_string_pretty(&Plan)
			.map_err(|Each| Fault::PlanFaultEnum::Write(format!("{Each}")))?,
	);

	Hosted::File::Writes::WriteChanged::Fn(Path, &Rendered).map_err(|Each| {
		Fault::PlanFaultEnum::Write(format!("{}: {Each}", Path.display()))
	})?;

	Ok(Plan)
}

use std::path::Path;

use super::{Fault, Input, Schema, Selection, Type};
