//! # Build::Resolution::Plan::Resolve_Generated: one helper leaf of the build-plan resolver
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Resolve_Generated` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Resolution::Plan` router; resolved plans are unchanged.

/// Resolve the canonical build context for one generated route profile.
///
/// `Overrides` are explicit `--Env KEY=VALUE` pairs from the caller. Only the
/// plan-critical keys are checked; an override that disagrees with the
/// canonical plan is refused rather than silently changing the build. Ambient
/// process environment variables for the same keys are checked identically.
///
/// # Errors
///
/// Returns `Enum::Refused` when a generated artifact is absent, when the
/// artifacts disagree with each other or with the route/decision resolvers,
/// when a required gate is missing from the FeatureCore closure, or when a
/// manual override conflicts with the plan.
pub(super) fn Fn(
	LandRoot: &Path,

	Name: &str,

	Descriptor:&'static crate::Build::Resolution::Profile_Descriptor::Descriptor,

	Overrides: &[(String, String)],

	Supplied: &[(String, String)],

	Configuration: &Configuration::MaintainConfigurationRow,
) -> ErrorResultType<Context> {
	let TOML_Path = LandRoot
		.join(Common::Profile::Layout::Build::GeneratedProfilesDirectory::Const)
		.join(format!("{Name}.toml"));

	let TOML_Text = Hosted::Scan::File::Text(&TOML_Path).map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"build plan: read {}: {Cause}",
			TOML_Path.display()
		))
	})?;

	let TOML_Value: toml::Value =
		toml::from_str(&TOML_Text).map_err(|Cause| {
			RuntimeErrorEnum::Refused(format!(
				"build plan: parse {}: {Cause}",
				TOML_Path.display()
			))
		})?;

	let Build_Profile = TOML_Value
		.get("build")
		.and_then(|Each| Each.get("profile"))
		.and_then(toml::Value::as_str)
		.unwrap_or("");

	if Build_Profile != Descriptor.Cargo_Profile {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: generated [build].profile '{Build_Profile}' \
			 != descriptor Cargo_Profile '{}'",
			Descriptor.Cargo_Profile
		)));
	}

	let Environment_Table = TOML_Value
		.get("env")
		.and_then(toml::Value::as_table)
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: generated profile TOML has no [env] table"
			))
		})?;

	let Get = |Key: &str| -> Option<String> {
		Environment_Table
			.get(Key)
			.and_then(toml::Value::as_str)
			.map(str::to_string)
	};

	let Snapshots =
		crate::FeatureCore::Resolve::All(LandRoot).map_err(|Cause| {
			RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: FeatureCore snapshots: {Cause}"
			))
		})?;

	let Snapshot = Snapshots
		.iter()
		.find(|Each| Each.Profile == Name)
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: FeatureCore has no profile snapshot"
			))
		})?;

	let Closure: Vec<String> = Snapshot.CargoFeatures.clone();

	if Closure.is_empty() {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: FeatureCore snapshot has no CargoFeatures \
			 closure"
		)));
	}

	let Snapshot_Identity = [
		("Profile", Name, Snapshot.Profile.as_str()),
		("Base", Descriptor.Base, Snapshot.Base.as_str()),
		(
			"CargoProfile",
			Descriptor.Cargo_Profile,
			Snapshot.CargoProfile.as_str(),
		),
	];

	for (Key, Expected, Actual) in &Snapshot_Identity {
		if *Expected != *Actual {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: FeatureCore snapshot {Key} '{Actual}' != \
				 descriptor '{Expected}'"
			)));
		}
	}

	if Snapshot.Reactor != Descriptor.Reactor {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: FeatureCore snapshot Reactor flag disagrees \
			 with descriptor"
		)));
	}

	// The one canonical feature composer; `Maintain Build` publishes the same
	// list from the resolved plan.
	let Canonical_Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::From_Descriptor(
			Descriptor,

			None,
		);

	let Descriptor_Features: Vec<String> =
		Descriptor.Features.iter().map(|Each| Each.to_string()).collect();

	if Descriptor_Features != Canonical_Features {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: descriptor Features {Descriptor_Features:?} != \
			 canonical composer {Canonical_Features:?}"
		)));
	}

	let TOML_Features: Vec<String> = Get("CargoFeatures")
		.unwrap_or_default()
		.split(',')
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect();

	if !TOML_Features.is_empty() && TOML_Features != Canonical_Features {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: generated TOML CargoFeatures {TOML_Features:?} \
			 != canonical composer {Canonical_Features:?}"
		)));
	}

	if Canonical_Features.first().map(String::as_str) != Some("FeatureCore")
		|| Canonical_Features
			.iter()
			.filter(|Each| Each.as_str() == "FeatureCore")
			.count()
			!= 1
	{
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: FeatureCore must be first and unique in \
			 {Canonical_Features:?}"
		)));
	}

	let Closure_Set: BBTreeSet<&str> =
		Closure.iter().map(String::as_str).collect();

	for Feature in &Canonical_Features {
		// DebugREPL is declared only by Mountain and is absent from the
		// FeatureCore registry closure; every other feature must be implied.
		if Feature.as_str() != "DebugREPL"
			&& !Closure_Set.contains(Feature.as_str())
		{
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: feature '{Feature}' is missing from the \
				 FeatureCore dependency closure"
			)));
		}
	}

	for Gate in Descriptor.Route_Features {
		if !Closure_Set.contains(*Gate) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: route gate '{Gate}' is missing from the \
				 FeatureCore dependency closure"
			)));
		}
	}

	let Rest_Kind =
		crate::Build::Resolution::Route::Output::Features::Is_Rest_Shell(
			Descriptor.Shell,
		);

	let Has = |Feature: &str| -> bool {
		Canonical_Features.iter().any(|Each| Each.as_str() == Feature)
	};

	if Descriptor.Reactor
		!= Has(
			crate::Build::Resolution::Route::Output::Features::Reactor_Umbrella,
		) {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: ReactorBackend membership disagrees with \
			 descriptor Reactor={}",
			Descriptor.Reactor
		)));
	}

	if Rest_Kind && Descriptor.Reactor {
		if !Has(
			crate::Build::Resolution::Route::Output::Features::Rest_Reactor_Gate,
		) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: Rest-kind Reactor profile lacks \
				 RestReactorBuild"
			)));
		}
	} else if Closure_Set.contains(
		crate::Build::Resolution::Route::Output::Features::Rest_Reactor_Gate,
	) {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: RestReactorBuild appears in the closure of a \
			 non-Rest or non-Reactor profile"
		)));
	}

	if Descriptor.DevLog != Closure_Set.contains("DevLog") {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: DevLog closure membership disagrees with \
			 descriptor DevLog={}",
			Descriptor.DevLog
		)));
	}

	if Descriptor.DevLog && !Has("DevLog") {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: debug profile lacks DevLog"
		)));
	}

	if Has("DebugREPL") != (Descriptor.DevLog && !Rest_Kind) {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: DebugREPL must be selected only for Mountain \
			 debug profiles (DevLog={}, Rest={Rest_Kind})",
			Descriptor.DevLog
		)));
	}

	if Has("DebugREPL") && !Has("DevLog") {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: DebugREPL requires DevLog"
		)));
	}

	// A variant shell environment (`--Variant/--Flavor`) may extend the
	// canonical Cargo features and Air features through the same composer; the
	// generated artifacts above are still validated against the canonical
	// composition.
	let Features = match Supplied_Value(Supplied, "CargoFeatures") {
		Some(Supplied_Cargo) => {
			crate::Build::Resolution::Route::Output::Cargo_Features::From_Descriptor(
				Descriptor,

				Some(Supplied_Cargo),
			)
		},

		None => Canonical_Features.clone(),
	};

	let TOML_Air_Features: Vec<String> = Get("AirFeatures")
		.unwrap_or_default()
		.split(',')
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect();

	let Expected_Air =
		crate::Build::Resolution::Route::Output::Cargo_Features::Air_Features(
			Descriptor.Reactor,
			Rest_Kind,
			None,
		);

	if TOML_Air_Features != Expected_Air {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: generated TOML AirFeatures {TOML_Air_Features:?} != \
			 canonical composer {Expected_Air:?}"
		)));
	}

	let mut Air_Rows: Vec<String> = Snapshot
		.Features
		.iter()
		.filter(|Row| Row.Enabled && Row.Owner == "Air")
		.map(|Row| Row.ID.clone())
		.collect();

	Air_Rows.sort();

	let mut Expected_Air_Sorted = TOML_Air_Features.clone();

	Expected_Air_Sorted.sort();

	if Air_Rows != Expected_Air_Sorted {
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: AirFeatures {TOML_Air_Features:?} != FeatureCore \
			 enabled Air rows {Air_Rows:?}"
		)));
	}

	if (Get("LAND_REACTOR_INDEXING").as_deref() == Some("1"))
		!= !TOML_Air_Features.is_empty()
	{
		return Err(RuntimeErrorEnum::Refused(format!(
			"build plan: {Name}: LAND_REACTOR_INDEXING does not match \
			 AirFeatures {TOML_Air_Features:?}"
		)));
	}

	let Reactor_Plan = Descriptor.Reactor
		|| Features.iter().any(|Each| {
			Each.as_str()

				== crate::Build::Resolution::Route::Output::Features::Reactor_Umbrella
		});

	let Supplied_Air = Supplied_Value(Supplied, "AirFeatures");

	let Air_Features = match (Reactor_Plan == Descriptor.Reactor, Supplied_Air) {
		(true, None) => TOML_Air_Features.clone(),

		_ => crate::Build::Resolution::Route::Output::Cargo_Features::Air_Features(
			Reactor_Plan,

			Rest_Kind,

			Supplied_Air,
		),
	};

	let Identity_Pairs: [(&str, String); 13] = [
		("LandPreset", Descriptor.Preset.to_string()),
		(
			Common::Domain::Route::Environment::Route,
			Descriptor.LandRoute.to_string(),
		),
		("Variant", Descriptor.Variant.to_string()),
		("Product", Descriptor.Product.to_string()),
		(
			Common::Domain::Route::Environment::Shell,
			Descriptor.Shell.to_string(),
		),
		(
			Common::Domain::Route::Environment::Workbench,
			Descriptor.Workbench.to_string(),
		),
		(
			Common::Domain::Route::Environment::Compile,
			Descriptor.Preset_Compile.to_string(),
		),
		(
			Common::Domain::Route::Environment::Transport,
			Descriptor.Transport.to_string(),
		),
		(
			Common::Domain::Route::Environment::ExtensionHost,
			Descriptor.ExtensionHost.to_string(),
		),
		("Pack", Descriptor.Pack.to_string()),
		("Boot", Descriptor.Boot.to_string()),
		(
			Common::Domain::Route::Environment::Profile,
			Descriptor.Base.to_string(),
		),
		("LandBundleProfile", Descriptor.Base.to_string()),
	];

	for (Key, Expected) in &Identity_Pairs {
		if Get(Key).as_deref() != Some(Expected.as_str()) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: generated TOML {Key}={:?} != descriptor \
				 {Expected:?}",
				Get(Key)
			)));
		}
	}

	if let Some(Icon_Variant) = Get("IconVariant") {
		if Icon_Variant != Descriptor.Icon {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: generated TOML IconVariant \
				 '{Icon_Variant}' != descriptor Icon '{}'",
				Descriptor.Icon
			)));
		}
	}

	// Cross-check the generated `LandBundle*` row against the live central
	// plan row the build and bundle stages resolve.
	let Route_Row = crate::Build::Resolution::Route::Profile::For_Profile::Fn(
		LandRoot,
		Descriptor.Base,
	)?;

	let Decision = crate::Build::Contract::Decision::Resolve::Fn(
		Descriptor.Base,
		Route_Row.as_ref(),
		&BBTreeMap::new(),
	)?;

	let Decision_Pairs: [(&str, String); 10] = [
		("LandBundleMode", Decision.Mode.clone()),
		("LandBundleVariant", Decision.Variant.clone()),
		("LandBundleRoute", Decision.Route.clone()),
		("LandBundleBase", Decision.Base.clone()),
		("LandBundleBuildID", Decision.BuildID.clone()),
		("LandBundleProfile", Decision.Profile.clone()),
		("LandBundleEntry", Decision.Entry.clone()),
		("LandBundleRelease", Decision.Release.to_string()),
		("LandBundleShims", Decision.Shims.join(" ")),
		("LandBundleOverlays", Decision.Overlays.join(" ")),
	];

	for (Key, Expected) in &Decision_Pairs {
		if Get(Key).as_deref() != Some(Expected.as_str()) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: generated TOML {Key}={:?} != \
				 Build::Contract::Decision {Expected:?}",
				Get(Key)
			)));
		}
	}

	// Manual overrides may not silently change the canonical plan.
	let Expected_For = |Key: &str| -> Option<String> {
		match Key {
			"CargoFeatures" => Some(Canonical_Features.join(",")),

			"AirFeatures" => Some(TOML_Air_Features.join(",")),

			"LAND_REACTOR_INDEXING" => {
				Some(match TOML_Air_Features.is_empty() {
					true => String::new(),

					false => String::from("1"),
				})
			},

			_ => Get(Key),
		}
	};

	for (Key, Value) in Overrides {
		if !Critical_Keys.contains(&Key.as_str()) {
			continue;
		}

		let Some(Expected) = Expected_For(Key) else {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: no canonical value for override {Key}"
			)));
		};

		if Normalize(Key, Value) != Normalize(Key, &Expected) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: manual override {Key}={Value} conflicts with the \
				 canonical plan for '{Name}' (expected {Key}={Expected})"
			)));
		}
	}

	for Key in Critical_Keys {
		let Some(Value) = Hosted::Environment::Read::String(Key) else {
			continue;
		};

		let Some(Expected) = Expected_For(Key) else {
			continue;
		};

		if Normalize(Key, &Value) != Normalize(Key, &Expected) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"build plan: ambient environment {Key}={Value} conflicts with \
				 the canonical plan for '{Name}' (expected {Key}={Expected})"
			)));
		}
	}

	let Icon = ::Icon::Variant::IconVariant::From_Key(Descriptor.Icon)
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"build plan: {Name}: unknown descriptor icon key '{}'",
				Descriptor.Icon
			))
		})?;

	let Out_Directory = match Rest_Kind {
		true => String::from("Element/Rest/Target/Microsoft/VSCode"),

		false => {
			Common::Profile::Layout::Build::ProfileOutputDirectory(
				match Descriptor.Cargo_Profile == "dev" {
					true => "debug",

					false => "release",
				},
			)
		},
	};

	let Staging = format!("{}/{}/{}", Descriptor.Preset, Icon.Label(), Name);

	let Commands = match Rest_Kind {
		true => vec![format!("Maintain Build --Profile {Name}")],

		false => {
			vec![format!("Maintain Build --Profile {Name} -- --no-bundle")]
		},
	};

	let Requires_Debug_REPL =
		Features.iter().any(|Each| Each.as_str() == "DebugREPL");

	let Plan = ResolutionPlanRow {
		Schema: String::from(Schema_ID),

		Profile: Name.to_string(),

		Base: Descriptor.Base.to_string(),

		Reactor: Descriptor.Reactor,

		Requires_Debug_REPL,

		Features,

		Air_Features,

		Route: Descriptor.Preset.to_string(),

		Land_Route: Descriptor.LandRoute.to_string(),

		Variant: Descriptor.Variant.to_string(),

		Bundle_Variant: Decision.Variant.clone(),

		Flavor: Descriptor.Flavor.to_string(),

		Icon: Descriptor.Icon.to_string(),

		Out_Directory,

		Staging: Staging.clone(),

		Bundle_Mode: Decision.Mode.clone(),

		Commands,

		Cargo_Profile: Descriptor.Cargo_Profile.to_string(),

		Release: Decision.Release,

		Shell: Descriptor.Shell.to_string(),

		Preset: Descriptor.Preset.to_string(),

		Package_Path: Staging,

		Build_ID: Decision.BuildID.clone(),

		Toolchain: ::Dependency::Toolchain::Rows(),
	};

	let Entry =
		Entry_For(LandRoot, Configuration, Descriptor.Base, &Route_Row)?;

	let Environment = Canonical_Environment(
		&Entry,
		Configuration,
		Descriptor.Base,
		&Route_Row,
		Overrides,
		Supplied,
		&Decision,
		&Plan.Features,
		&Plan.Icon,
		&Plan.Air_Features,
	);

	Ok(Context {
		Plan,

		Entry,

		Route: Route_Row,

		Decision,

		Environment,

		Server_Shell: Rest_Kind,
	})
}


use super::Fn::Fn as Fn;
use super::Entry_For::Fn as Entry_For;
use super::Canonical_Environment::Fn as Canonical_Environment;
use super::Supplied_Value::Fn as Supplied_Value;
use super::Normalize::Fn as Normalize;
use super::Schema_ID::Const as Schema_ID;
use super::Critical_Keys::Const as Critical_Keys;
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
