//! # Build::Resolution::Plan::JSON: one public build-plan resolver leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::JSON` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Render one plan as one pretty-printed JSON object.
///
/// # Errors
///
/// Returns a message when the plan cannot be serialized.
pub fn Fn(Plan: &ResolutionPlanRow) -> Result<String, String> {
	serde_json::to_string_pretty(Plan)
		.map_err(|Cause| format!("build plan JSON: {Cause}"))
}


use super::Fn::Fn as Fn;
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
