//! # Run::Values::Environment::Merge::Resolve::ApplyTemplateDefaults: the lowest-priority layer

/// Populate the template defaults, the lowest-priority layer.
pub(crate) fn Fn(Environment:&mut HashMap<String, String>) {

	Environment.entry("NODE_VERSION".to_string()).or_insert("22".to_string());

	Environment
		.entry("NODE_OPTIONS".to_string())
		.or_insert("--max-old-space-size=16384".to_string());

	Environment.entry("HOT_RELOAD".to_string()).or_insert("true".to_string());

	Environment.entry("WATCH".to_string()).or_insert("true".to_string());

	Environment
		.entry("LIVE_RELOAD_PORT".to_string())
		.or_insert(DefaultLiveReloadPort.to_string());

	Environment.entry("Level".to_string()).or_insert("silent".to_string());

	Environment.entry("RUST_LOG".to_string()).or_insert("info".to_string());
}

use std::collections::HashMap;

use crate::Run::Values::Fallback::Port::DefaultLiveReloadPort::Const as DefaultLiveReloadPort;
