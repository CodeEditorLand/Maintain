//! # Build::Resolution::Plan::Supplied_Value: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Supplied_Value` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// The last value one supplied variant environment sets for `Key`.
pub(super) fn Fn<'a>(
	Supplied: &'a [(String, String)],

	Key: &str,
) -> Option<&'a str> {
	Supplied
		.iter()
		.rev()
		.find(|(Name, _)| Name == Key)
		.map(|(_, Value)| Value.as_str())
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
