//! # Run::Environment::Debug: the debug flag
//!
//! ## What this is
//!
//! Whether the resolved environment marks the run as a debug run.
//!
//! ## What it refuses
//!
//! - A truthy value: only `true` counts.
//! - A guessed default: an absent flag is not a debug run.

use std::collections::HashMap;

use crate::Run::Fallback::DebugEnvironmentVariable::Const as DebugEnvironmentVariable;

/// Whether the environment marks the run as a debug run.
pub fn Fn(Environment:&HashMap<String, String>) -> bool {
	Environment
		.get(DebugEnvironmentVariable)
		.map(|Value| Value == "true")
		.unwrap_or(false)
}
