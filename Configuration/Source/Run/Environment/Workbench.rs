//! # Run::Environment::Workbench: the enabled workbench
//!
//! ## What this is
//!
//! The name of the first workbench flag that is on, in the fixed order
//! declared by `NAMES` (`Browser`, `Wind`, `Mountain`, `Electron`).
//!
//! ## What it refuses
//!
//! - A second order: the list is the order.
//! - A truthy value: only `true` turns a workbench on.

use std::collections::HashMap;

/// The workbench flags in their fixed precedence order; every reader uses
/// this one list instead of naming the workbenches again.
pub const NAMES:&[&str] = &["Browser", "Wind", "Mountain", "Electron"];

/// The name of the first workbench the environment enables.
pub fn Fn(Environment:&HashMap<String, String>) -> Option<String> {
	for Name in NAMES {
		let Enabled = Environment
			.get(*Name)
			.map(|Value| Value == "true")
			.unwrap_or(false);

		match Enabled {
			true => {
				return Some((*Name).to_string());
			},

			false => {},
		}
	}

	None
}
