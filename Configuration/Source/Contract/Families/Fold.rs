//! # Contract::Families::Fold: validate and fold the remaining-family schema slice
//!
//! ## Contract
//!
//! - `Types()` returns the slice; `Inputs()` returns the extra authoritative
//!   files its pins read; `Fold(&mut Vec<Type_Def>)` appends the slice to an
//!   existing schema so the one `Contract::Render` and the one
//!   `Contract::Derived` project every family without a second generator.
//! - `Validate(Root)` runs the shared `Facts::Validate_Schema` and
//!   `Facts::Check_Pins` over the slice and returns the typed report: type, pin
//!   and family counts, every pass/error check row, the error problems and the
//!   slice's canonical schema digest.
//!
//! ## Limits
//!
//! - Read-only; `Facts::Types()` already calls `Fold`, so callers must not
//!   apply it to the returned schema again. The canonical write path remains
//!   `Maintain Codegen DTO`.

use std::path::Path;

use super::{
	super::{Facts, Model::Type_Def},
	Definition,
};

use crate::Tools::Derive::CheckRow;

/// Typed result of validating the remaining-family slice.
#[derive(Debug, Clone)]
pub struct Report {

	pub Types:usize,

	pub Pins:usize,

	pub Families:usize,

	pub Checks:Vec<CheckRow>,

	pub Problems:Vec<String>,

	pub Digest:String,
}

/// The authored remaining-family slice.
pub fn Types() -> Vec<Type_Def> { Definition::Types() }

/// Extra authoritative inputs beyond `Contract::Facts::Inputs`.
pub fn Inputs() -> &'static [&'static str] { Definition::Inputs }

/// Append the slice to an existing schema vector.
pub fn Fold(Types:&mut Vec<Type_Def>) { Types.extend(Definition::Types()); }

/// Validate the slice structure and every drift pin at `Root`.
pub fn Validate(Root:&Path) -> Report {

	let Types = Definition::Types();

	let mut Problems = Facts::Validate_Schema(&Types);

	let Checks = Facts::Check_Pins(Root, &Types);

	for Row in &Checks {
		if Row.Level == "error" {
			Problems.push(format!("{}: {}", Row.Check, Row.Detail));
		}
	}

	let Pins:usize = Types.iter().map(|Each| Each.Pins.len()).sum();

	Report {
		Types:Types.len(),

		Pins,

		Families:Definition::Families().len(),

		Checks,

		Problems,

		Digest:Facts::Schema_Digest(&Types),
	}
}
