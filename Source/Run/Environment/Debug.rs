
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

use crate::Run::Fallback::DebugEnv::Const as DebugEnv;

/// Whether the environment marks the run as a debug run.
pub fn Fn(Env:&HashMap<String, String>) -> bool {
	Env.get(DebugEnv)
		.map(|Value| Value == "true")
		.unwrap_or(false)
}
