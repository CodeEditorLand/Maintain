//! # Build::Resolution::Plan::Normalize: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Normalize` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Normalize one override value for comparison with the canonical value.
pub(super) fn Fn(Key: &str, Value: &str) -> String {
	match Key {
		"CargoFeatures" | "AirFeatures" => {
			let mut Parts: Vec<&str> = Value
				.split(',')
				.map(str::trim)
				.filter(|Each| !Each.is_empty())
				.collect();

			Parts.sort_unstable();

			Parts.join(",")
		},

		"LAND_REACTOR_INDEXING" => {
			match Value.trim() {
				"0" | "false" => String::new(),

				Other => Other.to_string(),
			}
		},

		_ => Value.trim().to_string(),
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
