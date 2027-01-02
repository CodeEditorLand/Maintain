//! # Build::Resolution::Plan::Fn: one public build-plan resolver leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Fn` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Resolve the canonical plan for one profile from the workspace configuration.
///
/// # Errors
///
/// Returns `Enum::Refused` when the profile is unknown or the resolved
/// artifacts disagree with each other.
pub fn Fn(
	LandRoot: &Path,

	Name: &str,

	Overrides: &[(String, String)],
) -> ErrorResultType<ResolutionPlanRow> {
	let Configuration = Workspace_Configuration(LandRoot)?;

	Ok(Resolve(LandRoot, Name, Overrides, &[], &Configuration)?.Plan)
}


use super::Resolve::Fn as Resolve;
use super::Workspace_Configuration::Fn as Workspace_Configuration;
use super::ResolutionPlanRow::Struct as ResolutionPlanRow;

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
