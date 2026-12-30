//! # Run::Values::Environment::Switch::Watch: the watch-mode switch
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> bool`: true when the watch
//!   variable equals `"true"`, and true when the variable is absent.
//! - `MUST` treat any present value other than `"true"` as disabled.
//!
//! ## Limits
//!
//! - Reads only the supplied map; does not read process environment or flags.

/// Whether the environment enables watch mode.
pub fn Fn(Environment:&BBTreeMap<String, String>) -> bool {
	Environment
		.get(WatchEnvironmentVariable)
		.map(|Value| Value == "true")
		.unwrap_or(true)
}

use bbtree::unsync::BBTreeMap;

use crate::Run::Values::Fallback::Switch::WatchEnvironmentVariable::Const as WatchEnvironmentVariable;
