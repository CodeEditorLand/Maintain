//! # Build::Resolution::Plan::Resolve_Custom: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Resolve_Custom` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Resolve the canonical build context for a configured profile that has no
/// generated descriptor. The configured entry, Route record, Decision row and
/// shared feature composer remain the owners; this path only unifies them into
/// the same plan shape as a generated profile.
pub(super) fn Fn(
	LandRoot: &Path,

	Effective: &str,

	Resolved_Base: &str,

	Requested_Reactor: bool,

	Overrides: &[(String, String)],

	Supplied: &[(String, String)],

	Configuration: &Configuration::MaintainConfigurationRow,
) -> ErrorResultType<Context> {
	let Route_Row = crate::Build::Resolution::Route::Profile::For_Profile::Fn(
		LandRoot,
		Resolved_Base,
	)?;

	let Entry = Entry_For(LandRoot, Configuration, Resolved_Base, &Route_Row)?;

	let Web_Shell =
		crate::Build::Driver::CLI::Environment::Web::Fn(Resolved_Base, &Entry);

	let Preset_Shell = match &Route_Row {
		Some(Row) => {
			crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
				LandRoot,
				&Row.Preset,
			)?
			.map(|Each| Each.Shell)
			.unwrap_or_default()
		},

		None => String::new(),
	};

	let Server_Shell = (match &Route_Row {
		Some(Row) => {
			crate::Build::Resolution::Route::Preset::Is_Server_Shell::Fn(
				LandRoot,
				&Row.Preset,
			)?
		},

		None => false,
	}) || Web_Shell;

	let mut Environment = crate::Configuration::Profile::CLI::Merge::Dual::Fn(
		&Entry,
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

	if let Some(Row) = &Route_Row {
		for (Key, Value) in
			crate::Build::Resolution::Route::Output::Environment_Pairs::Fn(Row)
		{
			Environment.insert(Key.to_string(), Value);
		}
	}

	crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn(
		Resolved_Base,
		Entry.Features.is_some(),
		&mut Environment,
	);

	let Decision = crate::Build::Contract::Decision::Resolve::Fn(
		Resolved_Base,
		Route_Row.as_ref(),
		&Environment,
	)?;

	for (Key, Value) in
		crate::Build::Contract::Decision::Environment_Pairs::Fn(&Decision)
	{
		Environment.insert(Key.to_string(), Value);
	}

	let Supplied_Cargo = Environment.get("CargoFeatures").cloned();

	let Features = crate::Build::Resolution::Route::Output::Cargo_Features::Fn(
		LandRoot,
		Resolved_Base,
		Route_Row.as_ref().map(|Row| Row.Preset.as_str()),
		Requested_Reactor,
		Supplied_Cargo.as_deref(),
	)
	.map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!("route features: {Cause}"))
	})?;

	if !Features.is_empty() {
		Environment.insert(String::from("CargoFeatures"), Features.join(","));
	}

	let Supplied_Air = Environment.get("AirFeatures").map(String::as_str);

	let Air_Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::Air_Features(
			Requested_Reactor
				|| Features.iter().any(|Each| {
					Each.as_str()

				== crate::Build::Resolution::Route::Output::Features::Reactor_Umbrella
				}),
			Server_Shell,
			Supplied_Air,
		);

	if Air_Features.is_empty() {
		Environment.remove("AirFeatures");
	} else {
		Environment.insert(String::from("AirFeatures"), Air_Features.join(","));

		Environment
			.insert(String::from("LAND_REACTOR_INDEXING"), String::from("1"));
	}

	let Icon_Key = ::Icon::Variant::IconVariant::Of_Environment(&Environment)
		.Key()
		.to_string();

	let Icon =
		::Icon::Variant::IconVariant::From_Key(&Icon_Key).ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"build plan: {Effective}: unknown icon key '{Icon_Key}'"
			))
		})?;

	Environment.insert(String::from("IconVariant"), Icon_Key.clone());

	let Cargo_Profile = match Decision.Release {
		true => String::from("release"),

		false => String::from("dev"),
	};

	let Out_Directory = match Server_Shell {
		true => String::from("Element/Rest/Target/Microsoft/VSCode"),

		false => {
			Common::Profile::Layout::Build::ProfileOutputDirectory(
				match Cargo_Profile.as_str() {
					"dev" => "debug",

					_ => "release",
				},
			)
		},
	};

	let Shell = match Preset_Shell.is_empty() {
		true => {
			match Web_Shell {
				true => String::from("Browser"),

				false => String::from("Tauri"),
			}
		},

		false => Preset_Shell,
	};

	let Route_Name = Decision.Route.clone();

	let Staging = format!("{}/{}/{}", Route_Name, Icon.Label(), Effective);

	let Commands = match Server_Shell {
		true => vec![format!("Maintain Build --Profile {Effective}")],

		false => {
			vec![format!("Maintain Build --Profile {Effective} -- --no-bundle")]
		},
	};

	let Flavor = Environment.get("ProductFlavor").cloned().unwrap_or_default();

	let Variant =
		Route_Row.as_ref().map(|Row| Row.Variant.clone()).unwrap_or_default();

	let Requires_Debug_REPL =
		Features.iter().any(|Each| Each.as_str() == "DebugREPL");

	let Plan = ResolutionPlanRow {
		Schema: String::from(Schema_ID),

		Profile: Effective.to_string(),

		Base: Resolved_Base.to_string(),

		Reactor: Requested_Reactor,

		Features: Features.clone(),

		Air_Features: Air_Features.clone(),

		Route: Route_Name.clone(),

		Land_Route: Decision.LandRoute.clone(),

		Variant,

		Bundle_Variant: Decision.Variant.clone(),

		Flavor,

		Icon: Icon_Key,

		Out_Directory,

		Staging: Staging.clone(),

		Requires_Debug_REPL,

		Bundle_Mode: Decision.Mode.clone(),

		Commands,

		Cargo_Profile,

		Release: Decision.Release,

		Shell,

		Preset: Route_Name.clone(),

		Package_Path: Staging,

		Build_ID: Decision.BuildID.clone(),

		Toolchain: ::Dependency::Toolchain::Rows(),
	};

	Ok(Context {
		Plan,

		Entry,

		Route: Route_Row,

		Decision,

		Environment,

		Server_Shell,
	})
}


use super::Fn::Fn as Fn;
use super::Entry_For::Fn as Entry_For;
use super::Schema_ID::Const as Schema_ID;
use super::ResolutionPlanRow::Struct as ResolutionPlanRow;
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
