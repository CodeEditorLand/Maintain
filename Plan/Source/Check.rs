//! # Plan::Check: read a plan and check its schema
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result<Type::PlanPlanRow, Fault::PlanFaultEnum>`: reads a
//!   plan and refuses a schema other than `Schema::Const`.
//!
//! ## Limits
//!
//! - Does not validate that `Variant` is non-empty or that `Inputs` contains
//!   distinct IDs.

/// Read a plan and check its schema.
///
/// # Errors
///
/// Returns `Fault::PlanFaultEnum::Read` when the file cannot be read or parsed,
/// and `Fault::PlanFaultEnum::Schema` when the declared schema is not
/// `Schema::Const`.
pub fn Fn(Path: &Path) -> Result<Type::PlanPlanRow, Fault::PlanFaultEnum> {
	let Handle = std::fs::File::open(Path).map_err(|Each| {
		Fault::PlanFaultEnum::Read(format!("{}: {Each}", Path.display()))
	})?;

	let Plan: Type::PlanPlanRow = serde_json::from_reader(
		std::io::BufReader::new(Handle),
	)
	.map_err(|Each| {
		Fault::PlanFaultEnum::Read(format!("{}: {Each}", Path.display()))
	})?;

	if Plan.Schema != Schema::Const {
		return Err(Fault::PlanFaultEnum::Schema(Plan.Schema));
	}

	Ok(Plan)
}

use std::path::Path;

use super::{Fault, Schema, Type};
