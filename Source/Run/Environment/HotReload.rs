
//! # Run::Environment::HotReload: the hot-reload switch
//!
//! ## What this is
//!
//! Whether the resolved environment enables hot reload, defaulting to on.
//!
//! ## What it refuses
//!
//! - A truthy value: only `true` counts.
//! - A silent off: an absent flag means enabled.

use std::collections::HashMap;

use crate::Run::Fallback::HotReloadEnv::Const as HotReloadEnv;

/// Whether the environment enables hot reload.
pub fn Fn(Env:&HashMap<String, String>) -> bool {
	Env.get(HotReloadEnv)
		.map(|Value| Value == "true")
		.unwrap_or(true)
}
