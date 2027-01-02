//! # Build::Driver::CLI::Environment::Featureless_Defaults: apply the default build environment for a profile without a feature set (a route-only profile or the standalone run)

/// Apply the default build environment for a profile without a feature set
/// (a route-only profile or the standalone run). `HasFeatures` is true when
/// the profile declares its own feature map, in which case its environment is
/// authoritative and no default is supplied. `NODE_VERSION` is deliberately
/// not defaulted here: the build resolves it from the SideCar runtimes
/// provisioned for this host so the newest installed major wins.
pub(crate) fn Fn(
	Profile: &str,

	HasFeatures: bool,

	Environment: &mut BBTreeMap<String, String>,
) {
	if HasFeatures {
		return;
	}

	let Production = crate::Build::Resolution::Profile_Descriptor::Is_Release(
		Profile,
		Environment,
	);

	let Defaults: [(&str, &str); 4] = [
		(
			Hosted::Environment::Typed::NODE_ENV,
			match Production {
				true => Flags::Node_Environment_Production,

				false => Flags::Node_Environment_Development,
			},
		),
		(Flags::Bundle_Key, Flags::Bundle_Default),
		(Flags::Clean_Key, Flags::Clean_Default),
		(
			Flags::Compile_Key,
			match Production {
				true => Flags::Compile_Release_Default,

				false => Flags::Compile_Debug_Default,
			},
		),
	];

	for (Key, Value) in Defaults {
		Environment.entry(Key.to_string()).or_insert_with(|| Value.to_string());
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	Build::Driver::CLI::Resolve::Build::Fn as Build,
	Configuration::Profile::CLI::Merge::Flags,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
use self::Fn as Featureless_Defaults;
