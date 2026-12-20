//! # Run::Environment::Workbench: the enabled workbench
//!
//! ## Contract
//!
//! - `Fn(Environment:&HashMap<String, String>) -> Option<String>`: the name of
//!   the first entry in `Names` whose value is `"true"`.
//! - `MUST` apply the fixed `Names` order: `Browser`, `Wind`, `Mountain`,
//!   `Electron`.
//! - `Names`: the workbench flag names in precedence order.
//!
//! ## Limits
//!
//! - Treats any value other than `"true"` as disabled.
//! - Does not derive workbench names from profiles or configuration.

use std::collections::HashMap;

/// The workbench flags in their fixed precedence order; every reader uses
/// this one list instead of naming the workbenches again.
pub const Names:&[&str] = &["Browser", "Wind", "Mountain", "Electron"];

/// The name of the first workbench the environment enables.
pub fn Fn(Environment:&HashMap<String, String>) -> Option<String> {

	for Name in Names {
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
