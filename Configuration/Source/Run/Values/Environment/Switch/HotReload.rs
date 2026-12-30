//! # Run::Values::Environment::Switch::HotReload: the hot-reload switch
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> bool`: true when the
//!   hot-reload variable equals `"true"`, and true when the variable is absent.
//! - `MUST` treat any present value other than `"true"` as disabled.
//!
//! ## Limits
//!
//! - Reads only the supplied map; does not read process environment or flags.

/// Whether the environment enables hot reload.
pub fn Fn(Environment:&BBTreeMap<String, String>) -> bool {
	Environment
		.get(HotReloadEnvironmentVariable)
		.map(|Value| Value == "true")
		.unwrap_or(true)
}

use bbtree::unsync::BBTreeMap;

use crate::Run::Values::Fallback::Switch::HotReloadEnvironmentVariable::Const as HotReloadEnvironmentVariable;
