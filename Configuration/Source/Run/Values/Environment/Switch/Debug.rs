//! # Run::Values::Environment::Switch::Debug: the debug flag
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> bool`: true only when the
//!   debug variable equals `"true"`.
//! - `MUST NOT` treat any other value or an absent variable as a debug run.
//!
//! ## Limits
//!
//! - Reads only the supplied map; does not read process environment or flags.

/// Whether the environment marks the run as a debug run.
pub fn Fn(Environment:&BBTreeMap<String, String>) -> bool {
	Environment
		.get(DebugEnvironmentVariable)
		.map(|Value| Value == "true")
		.unwrap_or(false)
}

use bbtree::unsync::BBTreeMap;

use crate::Run::Values::Fallback::Switch::DebugEnvironmentVariable::Const as DebugEnvironmentVariable;
