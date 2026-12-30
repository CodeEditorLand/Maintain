//! # RunResolve::ApplyTemplateDefaults: the lowest-priority layer

/// Populate the template defaults, the lowest-priority layer.
pub(crate) fn Fn(Environment:&mut BBTreeMap<String, String>) {
	// The lowest-priority Node default is the newest runtime provisioned
	// under SideCar for this host; the shell, profile and overrides still win.
	if !Environment.contains_key("NODE_VERSION") {
		if let (Ok(Root), Ok(Triple)) = (
			::Runtime::Root::Fn::Fn(),
			::BuildTarget::Detect::Fn(),
		) {
			if let Ok(Version) =
				::BuildTarget::Node::Resolve::Fn(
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

use bbtree::unsync::BBTreeMap;

use ::RunFallback::Port::DefaultLiveReloadPort::Const as DefaultLiveReloadPort;
