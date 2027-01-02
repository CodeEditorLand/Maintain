//! # Build::Resolution::Plan::Workspace_Configuration: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Workspace_Configuration` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Load the workspace configuration, or the empty configuration the build CLI
/// uses when no default configuration file exists.
pub(super) fn Fn(
	LandRoot: &Path,
) -> ErrorResultType<Configuration::MaintainConfigurationRow> {
	let At = LandRoot.join(crate::Configuration::Load::Config_File);

	match crate::Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())
	{
		Ok(Configuration) => Ok(Configuration),

		Err(Cause) if !At.exists() => {
			Ok(Configuration::MaintainConfigurationRow {
				Version: String::new(),

				Workbench: None,

				Features: None,

				Binary: None,

				Profiles: BBTreeMap::new(),

				Templates: None,

				EnvironmentPrefixes: None,

				BuildCommands: None,

				EnvironmentVariables: None,

				CLI: None,
			})
		},

		Err(Cause) => {
			Err(RuntimeErrorEnum::Refused(format!(
				"build plan: Land configuration: {Cause}"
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
