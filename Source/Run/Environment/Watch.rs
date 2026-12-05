
//! # Run::Environment::Watch: the watch-mode switch
//!
//! ## What this is
//!
//! Whether the resolved environment enables watch mode, defaulting to on.
//!
//! ## What it refuses
//!
//! - A truthy value: only `true` counts.
//! - A silent off: an absent flag means enabled.

use std::collections::HashMap;

use crate::Run::Fallback::WatchEnv::Const as WatchEnv;

/// Whether the environment enables watch mode.
pub fn Fn(Env:&HashMap<String, String>) -> bool {
	Env.get(WatchEnv)
		.map(|Value| Value == "true")
		.unwrap_or(true)
}
