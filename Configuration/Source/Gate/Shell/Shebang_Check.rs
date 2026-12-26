//! # Gate::Shell::Shebang_Check: Every `.sh` must start with the sh shebang.
//!
//! ## Contract
//!
//! - `Fn`: Every `.sh` must start with the sh shebang.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

/// Every `.sh` must start with the sh shebang.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {

	let Shebang = crate::Gate::Shell::Shebang::Const;

	let mut Offending = Vec::new();

	for Script in crate::Gate::Shell::Scripts::Fn(LandRoot) {
		let Text = std::fs::read_to_string(&Script)
			.map_err(|Cause| format!("{}: {Cause}", Script.display()))?;

		let First = Text.lines().next().unwrap_or("");

		if First != Shebang {
			Offending.push(format!("{}: `{First}`", Script.display()));
		}
	}

	match Offending.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"every .sh must start with `{Shebang}`: {}",

				Offending.join(", ")
			))
		},
	}
}

use std::path::Path;
