//! # Build::Resolution::Plan: one canonical JSON build plan for a generated route profile
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Name, Overrides) -> Type<Struct>`: resolve the single build
//!   plan for one generated profile from the three generated artifacts:
//!   `.config/land/generated/profiles/<Name>.toml` (the route environment the
//!   cargo alias passes), `Profile_Descriptors.rs` (the route/feature
//!   descriptor) and `feature-core/profiles/<Name>.json` (the expanded
//!   FeatureCore dependency closure). The canonical feature list is composed by
//!   `Cargo_Features::From_Descriptor`, the same composer `Maintain Build`
//!   publishes.
//! - `JSON(&Struct) -> Result<String, String>`: render the plan as one
//!   pretty-printed JSON object with the keys `schema`, `profile`, `base`,
//!   `reactor`, `features`, `airFeatures`, `route`, `landRoute`, `variant`,
//!   `bundleVariant`, `flavor`, `icon`, `outDir`, `staging`,
//!   `requiresDebugRepl`, `bundleMode`, `commands`, `cargoProfile`, `release`,
//!   `shell`, `preset`, `packagePath` and `buildId`.
//! - `MUST` refuse when the generated TOML, the descriptor and the FeatureCore
//!   snapshot disagree, when a required gate is missing from the FeatureCore
//!   closure, or when an explicit `--Env` override or ambient process
//!   environment variable conflicts with the canonical plan.
//! - `MUST NOT` write files or run a build; it only reads generated data and
//!   the route table. Scripts and launchers consume this one plan instead of
//!   re-specifying profiles, feature lists, output paths or routes.
//!
//! ## Limits
//!
//! - Generated route profiles only. A custom profile without a descriptor keeps
//!   the existing `Build::Driver::CLI::Resolve::Build` fallback.
//! - `outDir` is the compiled artifact directory (`Target/<debug|release>` for
//!   desktop shells, `Element/Rest/Target/Microsoft/VSCode` for Rest-kind
//!   Browser/Node shells). `staging` is the package staging path relative to
//!   the package root (`<Preset>/<IconLabel>/<Profile>`), matching the matrix
//!   package layout.

/// The plan document schema identifier.
pub const Schema_ID:&str = "land.build-plan/1";

/// One canonical build plan for a generated route profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {
	/// The plan schema identifier.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The generated profile name, including the `-reactor` suffix.
	#[serde(rename = "profile")]
	pub Profile:String,

	/// The base route profile name (without `-reactor`).
	#[serde(rename = "base")]
	pub Base:String,

	/// Whether this is the Reactor variation of `Base`.
	#[serde(rename = "reactor")]
	pub Reactor:bool,

	/// The canonical Cargo feature list composed for this profile.
	#[serde(rename = "features")]
	pub Features:Vec<String>,

	/// The Air sidecar's Cargo feature list (`ReactorIndexing` for desktop
	/// Reactor profiles, empty otherwise).
	#[serde(rename = "airFeatures")]
	pub Air_Features:Vec<String>,

	/// The route preset name (`Bundled`, `WorkerBrowser`, `ServerNode`, ...).
	#[serde(rename = "route")]
	pub Route:String,

	/// The Wind route id (`R14`, `R23`, ...).
	#[serde(rename = "landRoute")]
	pub Land_Route:String,

	/// The canonical shell variant (`Bundled/Workbench`, `Mountain`, ...).
	#[serde(rename = "variant")]
	pub Variant:String,

	/// The bundle variant the `LandBundle*` plan row publishes.
	#[serde(rename = "bundleVariant")]
	pub Bundle_Variant:String,

	/// The product flavour table key (`IWTNMMMMMM`, ...).
	#[serde(rename = "flavor")]
	pub Flavor:String,

	/// The resolved icon variant key (`bundled`, `reactor`, ...).
	#[serde(rename = "icon")]
	pub Icon:String,

	/// The compiled artifact output directory relative to the Land root.
	#[serde(rename = "outDir")]
	pub Out_Dir:String,

	/// The package staging path relative to the package root.
	#[serde(rename = "staging")]
	pub Staging:String,

	/// Whether the profile must carry the `DebugREPL` gate for runtime probes.
	#[serde(rename = "requiresDebugRepl")]
	pub Requires_Debug_REPL:bool,

	/// The `LandBundleMode` value (`bundled` or `modules`).
	#[serde(rename = "bundleMode")]
	pub Bundle_Mode:String,

	/// The canonical build command lines for this profile.
	#[serde(rename = "commands")]
	pub Commands:Vec<String>,

	/// The Cargo compiler profile (`dev` or `release`).
	#[serde(rename = "cargoProfile")]
	pub Cargo_Profile:String,

	/// Whether this is a release build.
	#[serde(rename = "release")]
	pub Release:bool,

	/// The route preset's shell dimension (`Tauri`, `Electron`, `Browser`,
	/// `Node`).
	#[serde(rename = "shell")]
	pub Shell:String,

	/// The route preset name (same as `route`; kept for matrix consumers).
	#[serde(rename = "preset")]
	pub Preset:String,

	/// The package path relative to the package root (same as `staging`).
	#[serde(rename = "packagePath")]
	pub Package_Path:String,

	/// The resolved `LandBundleBuildID` for the base route plan row.
	#[serde(rename = "buildId")]
	pub Build_ID:String,
}

/// Resolve the canonical build plan for one generated route profile.
///
/// `Overrides` are explicit `--Env KEY=VALUE` pairs from the caller. Only the
/// plan-critical keys are checked; an override that disagrees with the
/// canonical plan is refused rather than silently changing the build. Ambient
/// process environment variables for the same keys are checked identically.
///
/// # Errors
///
/// Returns `Enum::Refused` when the profile has no generated descriptor or
/// generated artifacts, when the artifacts disagree with each other or with
/// the route/decision resolvers, when a required gate is missing from the
/// FeatureCore closure, or when a manual override conflicts with the plan.
pub fn Fn(
	LandRoot:&Path,

	Name:&str,

	Overrides:&[(String, String)],
) -> Type<Struct> {
	let Descriptor = crate::Build::Resolution::Profile_Descriptor::Find(Name)
		.ok_or_else(|| {
		Enum::Refused(format!(
			"build plan: profile '{Name}' has no generated descriptor \
					 (only generated route profiles have a canonical plan)"
		))
	})?;

	let Toml_Path = LandRoot
		.join(".config/land/generated/profiles")
		.join(format!("{Name}.toml"));

	let Toml_Text = std::fs::read_to_string(&Toml_Path).map_err(|Cause| {
		Enum::Refused(format!(
			"build plan: read {}: {Cause}",
			Toml_Path.display()
		))
	})?;

	let Toml_Value:toml::Value =
		toml::from_str(&Toml_Text).map_err(|Cause| {
			Enum::Refused(format!(
				"build plan: parse {}: {Cause}",
				Toml_Path.display()
			))
		})?;

	let Build_Profile = Toml_Value
		.get("build")
		.and_then(|Each| Each.get("profile"))
		.and_then(toml::Value::as_str)
		.unwrap_or("");

	if Build_Profile != Descriptor.Cargo_Profile {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: generated [build].profile '{Build_Profile}' \
			 != descriptor Cargo_Profile '{}'",
			Descriptor.Cargo_Profile
		)));
	}

	let Env_Table = Toml_Value
		.get("env")
		.and_then(toml::Value::as_table)
		.ok_or_else(|| {
			Enum::Refused(format!(
				"build plan: {Name}: generated profile TOML has no [env] table"
			))
		})?;

	let Get = |Key:&str| -> Option<String> {
		Env_Table.get(Key).and_then(toml::Value::as_str).map(str::to_string)
	};

	let Feature_Path = LandRoot
		.join(".config/land/generated/feature-core/profiles")
		.join(format!("{Name}.json"));

	let Feature_Text =
		std::fs::read_to_string(&Feature_Path).map_err(|Cause| {
			Enum::Refused(format!(
				"build plan: read {}: {Cause}",
				Feature_Path.display()
			))
		})?;

	let Feature_Value:serde_json::Value = serde_json::from_str(&Feature_Text)
		.map_err(|Cause| {
		Enum::Refused(format!(
			"build plan: parse {}: {Cause}",
			Feature_Path.display()
		))
	})?;

	let Closure:Vec<String> = Feature_Value
		.get("CargoFeatures")
		.and_then(serde_json::Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.filter_map(serde_json::Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	if Closure.is_empty() {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: FeatureCore snapshot has no CargoFeatures \
			 closure"
		)));
	}

	let Snapshot_Text = |Key:&str| -> String {
		Feature_Value
			.get(Key)
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string()
	};

	let Snapshot_Identity = [
		("Profile", Name, Snapshot_Text("Profile")),
		("Base", Descriptor.Base, Snapshot_Text("Base")),
		(
			"CargoProfile",
			Descriptor.Cargo_Profile,
			Snapshot_Text("CargoProfile"),
		),
	];

	for (Key, Expected, Actual) in &Snapshot_Identity {
		if *Expected != Actual.as_str() {
			return Err(Enum::Refused(format!(
				"build plan: {Name}: FeatureCore snapshot {Key} '{Actual}' != \
				 descriptor '{Expected}'"
			)));
		}
	}

	if Feature_Value.get("Reactor").and_then(serde_json::Value::as_bool)
		!= Some(Descriptor.Reactor)
	{
		return Err(Enum::Refused(format!(
			"build plan: {Name}: FeatureCore snapshot Reactor flag disagrees \
			 with descriptor"
		)));
	}

	// The one canonical feature composer; `Maintain Build` publishes the same
	// list through `Profile_Descriptor::Apply`.
	let Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::From_Descriptor(
			Descriptor,

			None,
		);

	let Descriptor_Features:Vec<String> =
		Descriptor.Features.iter().map(|Each| Each.to_string()).collect();

	if Descriptor_Features != Features {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: descriptor Features {Descriptor_Features:?} != \
			 canonical composer {Features:?}"
		)));
	}

	let Toml_Features:Vec<String> = Get("CargoFeatures")
		.unwrap_or_default()
		.split(',')
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect();

	if !Toml_Features.is_empty() && Toml_Features != Features {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: generated TOML CargoFeatures {Toml_Features:?} \
			 != canonical composer {Features:?}"
		)));
	}

	if Features.first().map(String::as_str) != Some("FeatureCore")
		|| Features.iter().filter(|Each| Each.as_str() == "FeatureCore").count()
			!= 1
	{
		return Err(Enum::Refused(format!(
			"build plan: {Name}: FeatureCore must be first and unique in \
			 {Features:?}"
		)));
	}

	let Closure_Set:std::collections::BTreeSet<&str> =
		Closure.iter().map(String::as_str).collect();

	for Feature in &Features {
		// DebugREPL is declared only by Mountain and is absent from the
		// FeatureCore registry closure; every other feature must be implied.
		if Feature.as_str() != "DebugREPL"
			&& !Closure_Set.contains(Feature.as_str())
		{
			return Err(Enum::Refused(format!(
				"build plan: {Name}: feature '{Feature}' is missing from the \
				 FeatureCore dependency closure"
			)));
		}
	}

	for Gate in Descriptor.Route_Features {
		if !Closure_Set.contains(*Gate) {
			return Err(Enum::Refused(format!(
				"build plan: {Name}: route gate '{Gate}' is missing from the \
				 FeatureCore dependency closure"
			)));
		}
	}

	let Rest_Kind =
		crate::Build::Resolution::Route::Output::Features::Is_Rest_Shell(
			Descriptor.Shell,
		);

	let Has = |Feature:&str| -> bool {
		Features.iter().any(|Each| Each.as_str() == Feature)
	};

	if Descriptor.Reactor
		!= Has(
			crate::Build::Resolution::Route::Output::Features::Reactor_Umbrella,
		) {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: ReactorBackend membership disagrees with \
			 descriptor Reactor={}",
			Descriptor.Reactor
		)));
	}

	if Rest_Kind && Descriptor.Reactor {
		if !Has(
			crate::Build::Resolution::Route::Output::Features::Rest_Reactor_Gate,
		) {
			return Err(Enum::Refused(format!(
				"build plan: {Name}: Rest-kind Reactor profile lacks \
				 RestReactorBuild"
			)));
		}
	} else if Closure_Set.contains(
		crate::Build::Resolution::Route::Output::Features::Rest_Reactor_Gate,
	) {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: RestReactorBuild appears in the closure of a \
			 non-Rest or non-Reactor profile"
		)));
	}

	if Descriptor.DevLog != Closure_Set.contains("DevLog") {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: DevLog closure membership disagrees with \
			 descriptor DevLog={}",
			Descriptor.DevLog
		)));
	}

	if Descriptor.DevLog && !Has("DevLog") {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: debug profile lacks DevLog"
		)));
	}

	if Has("DebugREPL") != (Descriptor.DevLog && !Rest_Kind) {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: DebugREPL must be selected only for Mountain \
			 debug profiles (DevLog={}, Rest={Rest_Kind})",
			Descriptor.DevLog
		)));
	}

	if Has("DebugREPL") && !Has("DevLog") {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: DebugREPL requires DevLog"
		)));
	}

	let Air_Features:Vec<String> = Get("AirFeatures")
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

	if Air_Features != Expected_Air {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: generated TOML AirFeatures {Air_Features:?} != \
			 canonical composer {Expected_Air:?}"
		)));
	}

	let mut Air_Rows:Vec<String> = Feature_Value
		.get("Features")
		.and_then(serde_json::Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.filter(|Row| {
					Row.get("Enabled").and_then(serde_json::Value::as_bool)
						== Some(true)
						&& Row.get("Owner").and_then(serde_json::Value::as_str)
							== Some("Air")
				})
				.filter_map(|Row| {
					Row.get("ID").and_then(serde_json::Value::as_str)
				})
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	Air_Rows.sort();

	let mut Expected_Air_Sorted = Air_Features.clone();

	Expected_Air_Sorted.sort();

	if Air_Rows != Expected_Air_Sorted {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: AirFeatures {Air_Features:?} != FeatureCore \
			 enabled Air rows {Air_Rows:?}"
		)));
	}

	let Reactor_Indexing = Get("LAND_REACTOR_INDEXING").as_deref() == Some("1");

	if Reactor_Indexing != !Air_Features.is_empty() {
		return Err(Enum::Refused(format!(
			"build plan: {Name}: LAND_REACTOR_INDEXING does not match \
			 AirFeatures {Air_Features:?}"
		)));
	}

	let Identity_Pairs:[(&str, String); 13] = [
		("LandPreset", Descriptor.Preset.to_string()),
		("LandRoute", Descriptor.LandRoute.to_string()),
		("Variant", Descriptor.Variant.to_string()),
		("Product", Descriptor.Product.to_string()),
		("LandShell", Descriptor.Shell.to_string()),
		("LandWorkbench", Descriptor.Workbench.to_string()),
		("LandCompile", Descriptor.Preset_Compile.to_string()),
		("LandTransport", Descriptor.Transport.to_string()),
		("LandExtensionHost", Descriptor.ExtensionHost.to_string()),
		("Pack", Descriptor.Pack.to_string()),
		("Boot", Descriptor.Boot.to_string()),
		("LandProfile", Descriptor.Base.to_string()),
		("LandBundleProfile", Descriptor.Base.to_string()),
	];

	for (Key, Expected) in &Identity_Pairs {
		if Get(Key).as_deref() != Some(Expected.as_str()) {
			return Err(Enum::Refused(format!(
				"build plan: {Name}: generated TOML {Key}={:?} != descriptor \
				 {Expected:?}",
				Get(Key)
			)));
		}
	}

	if let Some(Icon_Variant) = Get("IconVariant") {
		if Icon_Variant != Descriptor.Icon {
			return Err(Enum::Refused(format!(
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
		&std::collections::HashMap::new(),
	)?;

	let Decision_Pairs:[(&str, String); 10] = [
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
			return Err(Enum::Refused(format!(
				"build plan: {Name}: generated TOML {Key}={:?} != \
				 Build::Contract::Decision {Expected:?}",
				Get(Key)
			)));
		}
	}

	// Manual overrides may not silently change the canonical plan.
	let Expected_For = |Key:&str| -> Option<String> {
		match Key {
			"CargoFeatures" => Some(Features.join(",")),

			"AirFeatures" => Some(Air_Features.join(",")),

			"LAND_REACTOR_INDEXING" => {
				Some(match Air_Features.is_empty() {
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
			return Err(Enum::Refused(format!(
				"build plan: {Name}: no canonical value for override {Key}"
			)));
		};

		if Normalize(Key, Value) != Normalize(Key, &Expected) {
			return Err(Enum::Refused(format!(
				"build plan: manual override {Key}={Value} conflicts with the \
				 canonical plan for '{Name}' (expected {Key}={Expected})"
			)));
		}
	}

	for Key in Critical_Keys {
		let Ok(Value) = std::env::var(Key) else {
			continue;
		};

		let Some(Expected) = Expected_For(Key) else {
			continue;
		};

		if Normalize(Key, &Value) != Normalize(Key, &Expected) {
			return Err(Enum::Refused(format!(
				"build plan: ambient environment {Key}={Value} conflicts with \
				 the canonical plan for '{Name}' (expected {Key}={Expected})"
			)));
		}
	}

	let Icon = crate::Icon::Variant::Enum::From_Key(Descriptor.Icon)
		.ok_or_else(|| {
			Enum::Refused(format!(
				"build plan: {Name}: unknown descriptor icon key '{}'",
				Descriptor.Icon
			))
		})?;

	let Out_Dir = match Rest_Kind {
		true => String::from("Element/Rest/Target/Microsoft/VSCode"),

		false => {
			format!(
				"Target/{}",
				match Descriptor.Cargo_Profile == "dev" {
					true => "debug",

					false => "release",
				}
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

	let Requires_Debug_REPL = Has("DebugREPL");

	Ok(Struct {
		Schema:String::from(Schema_ID),

		Profile:Name.to_string(),

		Base:Descriptor.Base.to_string(),

		Reactor:Descriptor.Reactor,

		Requires_Debug_REPL,

		Features,

		Air_Features,

		Route:Descriptor.Preset.to_string(),

		Land_Route:Descriptor.LandRoute.to_string(),

		Variant:Descriptor.Variant.to_string(),

		Bundle_Variant:Decision.Variant.clone(),

		Flavor:Descriptor.Flavor.to_string(),

		Icon:Descriptor.Icon.to_string(),

		Out_Dir,

		Staging:Staging.clone(),

		Bundle_Mode:Decision.Mode.clone(),

		Commands,

		Cargo_Profile:Descriptor.Cargo_Profile.to_string(),

		Release:Decision.Release,

		Shell:Descriptor.Shell.to_string(),

		Preset:Descriptor.Preset.to_string(),

		Package_Path:Staging,

		Build_ID:Decision.BuildID.clone(),
	})
}

/// Render one plan as one pretty-printed JSON object.
///
/// # Errors
///
/// Returns a message when the plan cannot be serialized.
pub fn JSON(Plan:&Struct) -> Result<String, String> {
	serde_json::to_string_pretty(Plan)
		.map_err(|Cause| format!("build plan JSON: {Cause}"))
}

/// Normalize one override value for comparison with the canonical value.
fn Normalize(Key:&str, Value:&str) -> String {
	match Key {
		"CargoFeatures" | "AirFeatures" => {
			let mut Parts:Vec<&str> = Value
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

/// The plan-critical environment keys a manual override may not contradict.
const Critical_Keys:&[&str] = &[
	"CargoFeatures",
	"AirFeatures",
	"IconVariant",
	"LAND_REACTOR_INDEXING",
	"LandProfile",
	"LandBundleProfile",
	"LandBundleMode",
	"LandBundleVariant",
	"LandBundleRoute",
	"LandBundleBase",
	"LandBundleBuildID",
	"LandBundleRelease",
	"LandBundleEntry",
	"LandBundleShims",
	"LandBundleOverlays",
	"LandPreset",
	"LandRoute",
	"Variant",
	"Product",
	"Pack",
	"Boot",
	"LandShell",
	"LandWorkbench",
	"LandCompile",
	"LandTransport",
	"LandExtensionHost",
];

#[cfg(test)]
mod Tests {
	use std::path::{Path, PathBuf};

	use super::{Fn, JSON};

	fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

	/// The desktop debug base profile carries FeatureCore, DebugREPL and
	/// DevLog, stages under Bundled/Bundled, and requires the REPL probe gate.
	#[test]
	fn ResolvesDebugBundled() {
		let Plan =
			Fn(&Root(), "debug-bundled", &[]).expect("debug-bundled plan");

		assert_eq!(
			Plan.Features,
			vec![
				"FeatureCore".to_string(),
				"DebugREPL".to_string(),
				"DevLog".to_string(),
			]
		);

		assert!(Plan.Air_Features.is_empty());

		assert!(Plan.Requires_Debug_REPL);

		assert_eq!(Plan.Route, "Bundled");

		assert_eq!(Plan.Variant, "Bundled/Workbench");

		assert_eq!(Plan.Icon, "bundled");

		assert_eq!(Plan.Out_Dir, "Target/debug");

		assert_eq!(Plan.Staging, "Bundled/Bundled/debug-bundled");

		assert_eq!(Plan.Bundle_Mode, "bundled");

		assert_eq!(
			Plan.Commands,
			vec![
				"Maintain Build --Profile debug-bundled -- --no-bundle"
					.to_string()
			]
		);
	}

	/// The Reactor variation adds ReactorBackend before DebugREPL and selects
	/// ReactorIndexing for Air, with the Reactor icon and staging label.
	#[test]
	fn ResolvesDebugBundledReactor() {
		let Plan = Fn(&Root(), "debug-bundled-reactor", &[])
			.expect("debug-bundled-reactor plan");

		assert_eq!(
			Plan.Features,
			vec![
				"FeatureCore".to_string(),
				"ReactorBackend".to_string(),
				"DebugREPL".to_string(),
				"DevLog".to_string(),
			]
		);

		assert_eq!(Plan.Air_Features, vec!["ReactorIndexing".to_string()]);

		assert!(Plan.Requires_Debug_REPL);

		assert_eq!(Plan.Icon, "reactor");

		assert_eq!(Plan.Staging, "Bundled/Reactor/debug-bundled-reactor");

		assert_eq!(Plan.Base, "debug-bundled");

		assert!(Plan.Reactor);
	}

	/// Rest-kind Browser and Node profiles build the Rest tree, carry no
	/// Mountain-only DebugREPL gate, and stage under their own preset.
	#[test]
	fn ResolvesRestKindProfiles() {
		let Browser =
			Fn(&Root(), "debug-browser-bundled", &[]).expect("browser plan");

		assert_eq!(
			Browser.Features,
			vec!["FeatureCore".to_string(), "DevLog".to_string()]
		);

		assert!(!Browser.Requires_Debug_REPL);

		assert_eq!(Browser.Out_Dir, "Element/Rest/Target/Microsoft/VSCode");

		assert_eq!(
			Browser.Staging,
			"WorkerBrowser/Bundled/debug-browser-bundled"
		);

		assert_eq!(
			Browser.Commands,
			vec!["Maintain Build --Profile debug-browser-bundled".to_string()]
		);

		let Server =
			Fn(&Root(), "debug-server-node", &[]).expect("server plan");

		assert_eq!(Server.Shell, "Node");

		assert_eq!(Server.Out_Dir, "Element/Rest/Target/Microsoft/VSCode");

		let Web = Fn(&Root(), "web-browser", &[]).expect("web-browser plan");

		assert_eq!(Web.Features, vec!["FeatureCore".to_string()]);

		assert!(!Web.Requires_Debug_REPL);

		assert_eq!(Web.Bundle_Mode, "modules");

		assert_eq!(Web.Staging, "ServerBrowser/Default/web-browser");

		assert!(Web.Release);
	}

	/// A manual override that contradicts the plan is refused; a matching one
	/// and a non-critical key are accepted.
	#[test]
	fn RefusesConflictingManualOverride() {
		let Root = Root();

		let Conflict = Fn(
			&Root,
			"debug-bundled-reactor",
			&[(
				String::from("CargoFeatures"),
				String::from("FeatureCore,DevLog"),
			)],
		);

		assert!(Conflict.is_err(), "missing DebugREPL must be refused");

		let Match = Fn(
			&Root,
			"debug-bundled-reactor",
			&[(
				String::from("CargoFeatures"),
				String::from("FeatureCore,ReactorBackend,DebugREPL,DevLog"),
			)],
		);

		assert!(Match.is_ok(), "matching override is accepted");

		let Other = Fn(
			&Root,
			"debug-bundled",
			&[(String::from("Compiler"), String::from("Rest"))],
		);

		assert!(Other.is_ok(), "non-critical override is ignored");
	}

	/// The JSON document carries the requested camelCase keys.
	#[test]
	fn RendersCamelCaseJSON() {
		let Plan =
			Fn(&Root(), "debug-bundled", &[]).expect("debug-bundled plan");

		let Text = JSON(&Plan).expect("serialize");

		let Value:serde_json::Value =
			serde_json::from_str(&Text).expect("valid JSON");

		for Key in [
			"profile",
			"base",
			"features",
			"airFeatures",
			"route",
			"variant",
			"flavor",
			"icon",
			"outDir",
			"staging",
			"requiresDebugRepl",
			"bundleMode",
			"commands",
		] {
			assert!(Value.get(Key).is_some(), "missing JSON key {Key}");
		}

		assert_eq!(Value["profile"], "debug-bundled");

		assert_eq!(Value["requiresDebugRepl"], true);

		assert_eq!(Value["features"][0], "FeatureCore");
	}
}

use std::path::Path;

use serde::Serialize;

use crate::Runtime::Error::{Enum, Result::Type};
