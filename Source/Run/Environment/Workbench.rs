//! # Run::Environment::Workbench: the enabled workbench
//!
//! ## What this is
//!
//! The name of the first workbench flag that is on, in the fixed order
//! `Browser`, `Wind`, `Mountain`, `Electron`.
//!
//! ## What it refuses
//!
//! - A second order: the list is the order.
//! - A truthy value: only `true` turns a workbench on.

use std::collections::HashMap;

/// The name of the first workbench the environment enables.
pub fn Fn(Environment:&HashMap<String, String>) -> Option<String> {
	let Workbenches = [
		("Browser", "Browser"),
		("Wind", "Wind"),
		("Mountain", "Mountain"),
		("Electron", "Electron"),
	];

	for (Variable, Name) in Workbenches {
		let Enabled = Environment
			.get(Variable)
			.map(|Value| Value == "true")
			.unwrap_or(false);

		match Enabled {
			true => {
				return Some(Name.to_string());
			},

			false => {},
		}
	}

	None
}
