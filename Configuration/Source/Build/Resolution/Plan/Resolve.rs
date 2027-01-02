//! # Build::Resolution::Plan::Resolve: one public build-plan resolver leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Resolve` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Resolve the one canonical build context for a requested profile name.
///
/// `Overrides` are explicit caller overrides (the `--Env` pairs and the
/// flag-derived pairs the build CLI applies). `Supplied` is the variant shell
/// environment `Maintain Build --Variant/--Flavor` supplies; it may extend the
/// composed Cargo features and Air features but never relaxes the generated
/// artifact validation.
///
/// # Errors
///
/// Returns `Enum::Refused` when the profile is unknown, a generated artifact is
/// absent or disagrees with the canonical resolver, a required gate is missing
/// from the FeatureCore closure, or a manual override conflicts with the plan.
pub fn Fn(
	LandRoot: &Path,

	Name: &str,

	Overrides: &[(String, String)],

	Supplied: &[(String, String)],

	Configuration: &Configuration::MaintainConfigurationRow,
) -> ErrorResultType<Context> {
	let Suffix =
		crate::Build::Resolution::Route::Output::Features::Reactor_Suffix;

	let Requested_Reactor = Name.ends_with(Suffix);

	let Resolved_Base = crate::Configuration::Profile::CLI::Merge::Alias::Fn(
		match Requested_Reactor {
			true => Name.trim_end_matches(Suffix),

			false => Name,
		},
		Configuration,
	);

	let Effective = match Requested_Reactor {
		true => format!("{Resolved_Base}{Suffix}"),

		false => Resolved_Base.clone(),
	};

	if let Some(Descriptor) =
		crate::Build::Resolution::Profile_Descriptor::Find(&Effective)
	{
		return Resolve_Generated(
			LandRoot,
			&Effective,
			Descriptor,
			Overrides,
			Supplied,
			Configuration,
		);
	}

	Resolve_Custom(
		LandRoot,
		&Effective,
		&Resolved_Base,
		Requested_Reactor,
		Overrides,
		Supplied,
		Configuration,
	)
}


use super::Fn::Fn as Fn;
use super::Resolve_Generated::Fn as Resolve_Generated;
use super::Resolve_Custom::Fn as Resolve_Custom;
use super::Context::Struct as Context;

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
