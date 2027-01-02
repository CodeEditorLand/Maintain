//! # Build::Resolution::Plan::Canonical_Environment: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Canonical_Environment` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Compose the canonical resolved environment from the plan's resolved pieces.
pub(super) fn Fn(
	Entry: &Profile,

	Configuration: &Configuration::MaintainConfigurationRow,

	Base: &str,

	Route: &Option<Route_Row>,

	Overrides: &[(String, String)],

	Supplied: &[(String, String)],

	Decision: &Decision_Row,

	Features: &[String],

	Icon: &str,

	Air_Features: &[String],
) -> BBTreeMap<String, String> {
	let mut Environment = crate::Configuration::Profile::CLI::Merge::Dual::Fn(
		Entry,
		Configuration,
		false,
		&[],
		crate::Build::Driver::CLI::Environment::Relevant::Fn,
	);

	for (Key, Value) in Supplied {
		Environment.insert(Key.clone(), Value.clone());
	}

	for (Key, Value) in Overrides {
		Environment.insert(Key.clone(), Value.clone());
	}

	crate::Configuration::Profile::CLI::Merge::Flags::Default_Compiler(&mut Environment);

	crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn(
		Base,
		Entry.Features.is_some(),
		&mut Environment,
	);

	Publish_Resolved(
		Route,
		Decision,
		Features,
		Icon,
		Air_Features,
		&mut Environment,
	);

	Environment
}


use super::Fn::Fn as Fn;
use super::Publish_Resolved::Fn as Publish_Resolved;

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
