//! # Configuration::Profile::Environment: the environment a profile resolves to
//!
//! ## Contract
//!
//! - `Fn(Config, Name) -> BBTreeMap<String, String>`: the template environment
//!   values, overlaid by the profile's own `Environment` values, plus the
//!   workbench name returned by `Workbench::Default::Fn` mapped to `true`.
//! - `MUST` let the profile's value win over a template value for the same key
//!   (mechanism: `BBTreeMap::insert` after the template loop).
//!
//! ## Limits
//!
//! - Does not read the process environment; merging it is the caller's step.
//! - Does not include feature flags; `ConfigurationCore::Feature::Flags::Fn`
//!   turns those into variables.
//! - Does not expand shell syntax or resolve a template reference.
//! - Does not check that `Name` exists; an unknown name yields the template
//!   values plus the default workbench variable.

/// Resolve the environment variables one profile contributes.
pub fn Fn(
	Config: &MaintainConfigurationRow,

	Name: &str,
) -> BBTreeMap<String, String> {
	let mut Vars: BBTreeMap<String, String> = match &Config.Templates {
		Some(Templates) => {
			Templates
				.Environment
				.iter()
				.map(|(Key, Value)| (Key.clone(), Value.clone()))
				.collect()
		},

		None => BBTreeMap::new(),
	};

	if let Some(Found) = Config.Profiles.get(Name) {
		if let Some(Values) = &Found.Environment {
			Vars.extend(
				Values.iter().map(|(Key, Value)| (Key.clone(), Value.clone())),
			);
		}
	}

	Vars.insert(
		crate::Configuration::Workbench::Default::Fn(Config, Name),
		"true".to_string(),
	);

	Vars
}

use bbtree::unsync::BBTreeMap;

use crate::Configuration::MaintainConfigurationRow;
