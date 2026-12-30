//! # Run::Values::Environment::Merge::Workbench: the enabled workbench
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> Option<String>`: the name
//!   of the first entry in `Names::Const` whose value is `"true"`.
//! - `MUST` apply the fixed `Names::Const` order: `Browser`, `Wind`,
//!   `Mountain`, `Electron`.
//! - `Names::Const`: the workbench flag names in precedence order.
//!
//! ## Limits
//!
//! - Treats any value other than `"true"` as disabled.
//! - Does not derive workbench names from profiles or configuration.

pub mod Names;

/// The name of the first workbench the environment enables.
pub fn Fn(Environment:&BBTreeMap<String, String>) -> Option<String> {
	for Name in Names::Const {
		match Environment
			.get(*Name)
			.map(|Value| Value == "true")
			.unwrap_or(false)
		{
			true => {
				return Some((*Name).to_string());
			},

			false => {},
		}
	}

	None
}

use bbtree::unsync::BBTreeMap;
