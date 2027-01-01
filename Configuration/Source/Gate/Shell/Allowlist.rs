//! # Gate::Shell::Allowlist: Every `.sh` filename must be in the allowlist.
//!
//! ## Contract
//!
//! - `Fn`: Every `.sh` filename must be in the allowlist.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

/// Every `.sh` filename must be in the allowlist.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {

	let mut Offending = Vec::new();

	for Script in crate::Gate::Shell::Scripts::Fn(LandRoot) {
		if !crate::Gate::Shell::Allowed::Const.contains(
			&Script.file_name().and_then(|Each| Each.to_str()).unwrap_or(""),
		) {
			Offending.push(Script.display().to_string());
		}
	}

	match Offending.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"only Run.sh and prepublishOnly.sh are allowed: {}",

				Offending.join(", ")
			))
		},
	}
}

use std::path::Path;
