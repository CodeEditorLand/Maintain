//! # Run::Values::Environment::Merge::Resolve::ApplyTemplateDefaults: the lowest-priority layer

/// Populate the template defaults, the lowest-priority layer.
pub(crate) fn Fn(Environment:&mut HashMap<String, String>) {

	// The lowest-priority Node default is the newest runtime provisioned
	// under SideCar for this host; the shell, profile and overrides still win.
	if !Environment.contains_key("NODE_VERSION") {
		if let (Ok(Root), Ok(Triple)) = (
			crate::Runtime::Root::Fn::Fn(),

			crate::Build::Contract::Target::Detect::Fn(),
		) {
			if let Ok(Version) =
				crate::Build::Contract::Target::Node::Resolve::Fn(
					&Root, &Triple, None,
				) {
				Environment.insert("NODE_VERSION".to_string(), Version);
			}
		}
	}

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
