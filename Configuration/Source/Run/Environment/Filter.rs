//! # Run::Environment::Filter: the run-variable filter
//!
//! ## What this is
//!
//! The subset of an environment a run owns: the Node.js, hot-reload, watch,
//! live-reload, logging, workbench and flavour variables, by prefix.
//!
//! ## What it refuses
//!
//! - A renamed prefix: every prefix is the shipped spelling.
//! - A dropped workbench: the workbench flags come from the one workbench
//!   registry.

use std::collections::HashMap;

/// Keep only the variables a run owns.
pub fn Fn(Environment:&HashMap<String, String>) -> HashMap<String, String> {
	let RunPrefixes = [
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
	];

	Environment
		.iter()
		.filter(|(Key, _)| {
			super::Workbench::Names.iter().any(|Name| Key.starts_with(Name))
				|| RunPrefixes.iter().any(|Prefix| Key.starts_with(Prefix))
		})
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect()
}
