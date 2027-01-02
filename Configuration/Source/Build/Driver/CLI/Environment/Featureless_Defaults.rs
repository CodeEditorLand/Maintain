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
			"NODE_ENV",
			match Production {
				true => "production",

				false => "development",
			},
		),
		("Bundle", "true"),
		("Clean", "true"),
		(
			"Compile",
			match Production {
				true => "true",

				false => "false",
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
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
use self::Fn as Featureless_Defaults;
