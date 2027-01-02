//! # Build::Resolution::Plan::Publish_Resolved: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Publish_Resolved` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Publish the resolved Route row, Decision row, Cargo features, icon key and
/// Air features into one build environment. The one shared projection used by
/// both `Context::Publish` and `Canonical_Environment` so the two never drift.
pub(super) fn Fn(
	Route: &Option<Route_Row>,

	Decision: &Decision_Row,

	Features: &[String],

	Icon: &str,

	Air_Features: &[String],

	Environment: &mut BBTreeMap<String, String>,
) {
	if let Some(Row) = Route {
		for (Key, Value) in
			crate::Build::Resolution::Route::Output::Environment_Pairs::Fn(Row)
		{
			Environment.insert(Key.to_string(), Value);
		}
	}

	for (Key, Value) in
		crate::Build::Contract::Decision::Environment_Pairs::Fn(Decision)
	{
		Environment.insert(Key.to_string(), Value);
	}

	if !Features.is_empty() {
		Environment.insert(String::from("CargoFeatures"), Features.join(","));
	}

	Environment.insert(String::from("IconVariant"), Icon.to_string());

	if Air_Features.is_empty() {
		Environment.remove("AirFeatures");
	} else {
		Environment.insert(String::from("AirFeatures"), Air_Features.join(","));

		Environment
			.insert(String::from("LAND_REACTOR_INDEXING"), String::from("1"));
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
