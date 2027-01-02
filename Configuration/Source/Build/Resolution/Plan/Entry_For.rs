//! # Build::Resolution::Plan::Entry_For: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Entry_For` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Resolve the profile entry a build prints and merges: the configured entry
/// when the file declares it, otherwise the Route-record entry synthesized for
/// a route-only profile.
pub(super) fn Fn(
	LandRoot: &Path,

	Configuration: &Configuration::MaintainConfigurationRow,

	Resolved: &str,

	Route: &Option<Route_Row>,
) -> ErrorResultType<Profile> {
	match (Configuration.Profiles.get(Resolved).cloned(), Route) {
		(Some(Found), _) => Ok(Found),

		(None, Some(Row)) => {
			let mut Environment: BBTreeMap<String, String> = BBTreeMap::new();

			for (Key, Value) in
				crate::Build::Resolution::Route::Output::Environment_Pairs::Fn(
					Row,
				) {
				Environment.insert(Key.to_string(), Value);
			}

			Ok(Profile {
				Description: Some(format!(
					"Route profile for preset {} (single Route record)",
					Row.Preset
				)),

				Workbench: Some(Row.Variant.clone()),

				Environment: Some(Environment),

				Features: None,
			})
		},

		(None, None) => {
			Err(RuntimeErrorEnum::Refused(format!(
				"Profile '{Resolved}' not found. Available profiles: {}; route \
			 profiles: {}",
				Configuration
					.Profiles
					.keys()
					.cloned()
					.collect::<Vec<_>>()
					.join(", "),
				match crate::Build::Resolution::Route::Profile::All_Profiles::Fn(
					LandRoot
				) {
					Ok(Rows) =>
						Rows.iter()
							.map(|Each| Each.Profile.clone())
							.collect::<Vec<_>>()
							.join(", "),

					Err(_) => String::new(),
				}
			)))
		},
	}
}


use super::Fn::Fn as Fn;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::Serialize;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{
	Build::{
		Contract::Decision::ContractDecisionRow as Decision_Row,
		Resolution::Route::Table::Route_Row::TableRoute_Row as Route_Row,
	},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
