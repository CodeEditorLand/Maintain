//! # Run::Values::Environment::Merge::Filter: the run-variable filter
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> BBTreeMap<String, String>`:
//!   keep entries whose key starts with a `Workbench::Names::Const` entry or
//!   one of `NODE_`, `HOT_`, `WATCH`, `LIVE_`, `AIR_`, `RUST_`, `Bundle`,
//!   `Clean`, `Compile`, `Debug`, `Dependency` or `Level`.
//! - `MUST` include every key that starts with a workbench name from
//!   `Workbench::Names::Const`.
//!
//! ## Limits
//!
//! - Prefix matching is case-sensitive and does not normalise values.
//! - Does not merge or validate the environment.

/// Keep only the variables a run owns.
pub fn Fn(Environment:&BBTreeMap<String, String>) -> BBTreeMap<String, String> {
	Environment
		.iter()
		.filter(|(Key, _)| {
			super::Workbench::Names::Const
				.iter()
				.any(|Name| Key.starts_with(Name))
				|| [
					"NODE_",
					"HOT_",
					"WATCH",
					"LIVE_",
					"AIR_",
					"RUST_",
					"Bundle",
					"Clean",
					"Compile",
					"Debug",
					"Dependency",
					"Level",
				]
				.iter()
				.any(|Prefix| Key.starts_with(Prefix))
		})
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect()
}

use bbtree::unsync::BBTreeMap;
