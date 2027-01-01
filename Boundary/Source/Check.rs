//! # Boundary::Check: the hard Maintain boundary gate
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<String, String>`: hard gate.
//! - `Check_Elements::Fn(LandRoot) -> Result<String, String>`: hard
//!   cross-Element gate over `Elements`.
//!
//! ## Limits
//!
//! - Reports only; each scan lives in `Report` and `Elements`.
//!
//! Schema index: this file declares its children and owns `Fn`.

pub mod Check_Elements;

/// Run the hard Maintain boundary gate.
///
/// # Errors
///
/// Returns the boundary detail when any forbidden reference, file, dependency
/// or cross-plane facade is present, or when the report cannot be produced.
pub fn Fn(LandRoot: &Path) -> Result<String, String> {

	let Summary = Report::Fn(LandRoot)?;

	match Summary.Passed() {
		true => Ok(Summary.Detail()),

		false => {
			let mut Parts: Vec<String> = Vec::new();

			if !Summary.Forbidden_Refs.is_empty() {
				Parts.push(format!(
					"forbidden refs: {}",

					Summary.Forbidden_Refs.join(", ")
				));
			}

			if !Summary.Research_Files.is_empty() {
				Parts.push(format!(
					"forbidden files: {}",

					Summary.Research_Files.join(", ")
				));
			}

			if !Summary.Forbidden_Deps.is_empty() {
				Parts.push(format!(
					"forbidden deps: {}",

					Summary.Forbidden_Deps.join(", ")
				));
			}

			if !Summary.Facades.is_empty() {
				Parts.push(format!("facades: {}", Summary.Facades.join(", ")));
			}

			Err(format!("{}; {}", Summary.Detail(), Parts.join("; ")))
		},
	}
}

use std::path::Path;

use super::Report;
