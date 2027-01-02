//! # Build::Package::Tests::Support::Source::Empty_Configuration: an empty Maintain configuration row

/// An empty Maintain configuration row with no binary, commands or overrides.
pub(crate) fn Fn() -> crate::Configuration::MaintainConfigurationRow {
	crate::Configuration::MaintainConfigurationRow {
		Binary: None,

		BuildCommands: None,

		CLI: None,

		EnvironmentPrefixes: None,

		EnvironmentVariables: None,

		Features: None,

		Profiles: BBTreeMap::new(),

		Templates: None,

		Version: String::from("1"),

		Workbench: None,
	}
}

use bbtree::unsync::BBTreeMap;
