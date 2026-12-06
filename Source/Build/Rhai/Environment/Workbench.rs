//! # Build::Rhai::Environment::Workbench: the workbench variables
//!
//! ## What this is
//!
//! Turns one workbench name into its two variables: the name itself set to
//! `true`, and `WORKBENCH_TYPE` set to the name.
//!
//! ## Why it exists
//!
//! The build reads its workbench as a flag (`Mountain=true`) and the scripts
//! read it as a value (`WORKBENCH_TYPE`). One producer means both spellings
//! are set together, so a build cannot see one and miss the other.
//!
//! ## What it refuses
//!
//! - A second spelling: the two names are stated once.
//! - A renamed value: the workbench name is passed through unchanged.

use std::collections::HashMap;

/// The environment variables one workbench contributes.
pub fn Fn(WorkbenchType:&str) -> HashMap<String, String> {
	let mut Environment = HashMap::new();

	// The workbench type as a flag.
	Environment.insert(WorkbenchType.to_string(), "true".to_string());

	// The workbench type as a value.
	Environment.insert("WORKBENCH_TYPE".to_string(), WorkbenchType.to_string());

	Environment
}
