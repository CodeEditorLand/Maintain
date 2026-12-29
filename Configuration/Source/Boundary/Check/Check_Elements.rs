//! # Boundary::Check::Check_Elements: the hard cross-Element boundary gate
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<String, String>`: hard cross-Element gate over
//!   `Elements`.
//!
//! ## Limits
//!
//! - Reports only; each Element's audit lives in `Elements::Fn`.

/// Run the hard cross-Element boundary gate.
///
/// # Errors
///
/// Returns the failing Element details when any Element is undeclared or
/// carries forbidden references/files/dependencies/packages/facades/manifests.
pub fn Fn(LandRoot:&Path) -> Result<String, String> {
	let Summaries = Elements::Fn(LandRoot)?;

	let Failed:Vec<String> = Summaries
		.iter()
		.filter(|Each| !Each.Passed())
		.map(|Each| {
			let mut Parts = vec![Each.Detail()];

			if !Each.Forbidden_Refs.is_empty() {
				Parts.push(format!("refs: {}", Each.Forbidden_Refs.join(", ")));
			}

			if !Each.Forbidden_Files.is_empty() {
				Parts.push(format!(
					"files: {}",
					Each.Forbidden_Files.join(", ")
				));
			}

			if !Each.Forbidden_Deps.is_empty() {
				Parts.push(format!("deps: {}", Each.Forbidden_Deps.join(", ")));
			}

			if !Each.Forbidden_Packages.is_empty() {
				Parts.push(format!(
					"packages: {}",
					Each.Forbidden_Packages.join(", ")
				));
			}

			if !Each.Facades.is_empty() {
				Parts.push(format!("facades: {}", Each.Facades.join(", ")));
			}

			if !Each.Manifests.is_empty() {
				Parts
					.push(format!("emit state: {}", Each.Manifests.join(", ")));
			}

			Parts.join("; ")
		})
		.collect();

	match Failed.is_empty() {
		true => {
			Ok(format!(
				"{} Elements audited; all declare plane/owner and carry no forbidden artifacts",
				Summaries.len()
			))
		},

		false => {
			Err(format!(
				"{} Element boundary failure(s): {}",
				Failed.len(),
				Failed.join(" | ")
			))
		},
	}
}

use std::path::Path;

use super::super::Elements;
