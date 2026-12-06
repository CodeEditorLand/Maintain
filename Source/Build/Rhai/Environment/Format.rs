//! # Build::Rhai::Environment::Format: the map as printable lines
//!
//! ## What this is
//!
//! Renders a resolved environment map as sorted `  KEY=VALUE` lines.
//!
//! ## Why it exists
//!
//! A verbose build and a dry run both print the environment they resolved.
//! One renderer means the two cannot print the same map in two orders, and a
//! reader can diff two runs.
//!
//! ## What it refuses
//!
//! - An unsorted order: the keys are sorted by name.
//! - A hidden entry: every pair is printed.
//! - A second indent: the two spaces are the format.

use std::collections::HashMap;

/// Render `EnvironmentVariables` as sorted, indented `KEY=VALUE` lines.
pub fn Fn(EnvironmentVariables:&HashMap<String, String>) -> String {
	let mut Entries:Vec<_> = EnvironmentVariables.iter().collect();

	Entries.sort_by_key(|(Key, _)| *Key);

	Entries
		.iter()
		.map(|(Key, Value)| format!("  {}={}", Key, Value))
		.collect::<Vec<_>>()
		.join("\n")
}
