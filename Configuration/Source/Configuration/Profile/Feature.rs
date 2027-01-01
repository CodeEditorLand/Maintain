//! # Configuration::Profile::Feature: the feature flags a profile resolves to
//!
//! ## Contract
//!
//! - `Fn(Config, Name) -> BBTreeMap<String, bool>`: every declared feature at
//!   its `Default` (or `false` when absent), overlaid by the profile's own
//!   `Features` values.
//! - `MUST` give every declared feature an answer (mechanism: the loop over
//!   `Config.Features` with `unwrap_or(false)`).
//!
//! ## Limits
//!
//! - Does not require a profile flag to be declared: a flag the profile names
//!   is inserted even when `Config.Features` omits it.
//! - Does not apply `DependsOn` or check that a dependency is enabled.
//! - Does not check that `Name` exists; an unknown name yields the declared
//!   defaults.

/// Resolve the feature flags one profile contributes.
pub fn Fn(
	Config: &MaintainConfigurationRow,

	Name: &str,
) -> BBTreeMap<String, bool> {
	let mut Flags: BBTreeMap<String, bool> = match &Config.Features {
		Some(Declared) => {
			Declared
				.iter()
				.map(|(Key, Value)| {
					(Key.clone(), Value.Default.unwrap_or(false))
				})
				.collect()
		},

		None => BBTreeMap::new(),
	};

	if let Some(Found) = Config.Profiles.get(Name) {
		if let Some(Values) = &Found.Features {
			Flags.extend(
				Values.iter().map(|(Key, Value)| (Key.clone(), *Value)),
			);
		}
	}

	Flags
}

use bbtree::unsync::BBTreeMap;

use crate::Configuration::MaintainConfigurationRow;
