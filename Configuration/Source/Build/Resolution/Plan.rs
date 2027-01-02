//! # Build::Resolution::Plan: the one canonical build plan and resolver
//!
//! ## Contract
//!
//! - `Resolve(LandRoot, Name, Overrides, Supplied, Configuration) ->
//!   Type<Context>`: the sole resolver for `Maintain Build`, `Run`,
//!   `ShowProfile`, `ValidateProfile`, `Resolve`, `Plan`, `--DryRun` and
//!   packaging. It follows a profile alias, resolves the `-reactor` variation
//!   of a route profile, and resolves a configured profile that has no
//!   generated descriptor from the same tables. A generated profile is resolved
//!   from the three generated artifacts:
//!   `.config/land/generated/profiles/<Name>.toml` (the route environment the
//!   cargo alias passes), `Profile_Descriptors.rs` (the route/feature
//!   descriptor) and the typed `FeatureCore::Resolve::All` snapshots (the
//!   expanded FeatureCore dependency closure, capabilities and defines). No
//!   generated JSON snapshot is read. The canonical feature list is composed by
//!   `Cargo_Features::From_Descriptor`, the same composer `Maintain Build`
//!   publishes.
//! - `Context`: the plan plus the resolved profile entry, Route row, Decision
//!   row, canonical environment and server-shell classification. Every CLI
//!   consumer reads these fields instead of resolving the route, features,
//!   icon, Air features, bundle row or output paths again.
//! - `Publish(&Context, &mut Environment)`: publish the resolved Route row,
//!   Decision row, Cargo features, icon key and Air features into one build
//!   environment.
//! - `Fn(LandRoot, Name, Overrides) -> Type<Struct>` /
//!   `With_Configuration(...)`: the plan-only projections for scripts,
//!   `Maintain Build Plan` and the package emitter.
//! - `JSON(&Struct) -> Result<String, String>`: render the plan as one
//!   pretty-printed JSON object with the keys `schema`, `profile`, `base`,
//!   `reactor`, `features`, `airFeatures`, `route`, `landRoute`, `variant`,
//!   `bundleVariant`, `flavor`, `icon`, `outDir`, `staging`,
//!   `requiresDebugRepl`, `bundleMode`, `commands`, `cargoProfile`, `release`,
//!   `shell`, `preset`, `packagePath`, `buildId` and `toolchain`.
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
//! - A configured profile without a generated descriptor is resolved from its
//!   configured entry, the Route record and the shared feature composer; its
//!   compiler profile follows the resolved `Release` flag because it has no
//!   generated pairing row.
//! - `outDir` is the compiled artifact directory (`Target/<debug|release>` for
//!   desktop shells, `Element/Rest/Target/Microsoft/VSCode` for Rest-kind
//!   Browser/Node shells). `staging` is the package staging path relative to
//!   the package root (`<Preset>/<IconLabel>/<Profile>`), matching the matrix
//!   package layout.

/// The plan document schema identifier.
pub const Schema_ID: &str = "land.build-plan/1";

/// One canonical build plan for a generated route profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolutionPlanRow {
	/// The plan schema identifier.
	#[serde(rename = "schema")]
	pub Schema: String,

	/// The generated profile name, including the `-reactor` suffix.
	#[serde(rename = "profile")]
	pub Profile: String,

	/// The base route profile name (without `-reactor`).
	#[serde(rename = "base")]
	pub Base: String,

	/// Whether this is the Reactor variation of `Base`.
	#[serde(rename = "reactor")]
	pub Reactor: bool,

	/// The canonical Cargo feature list composed for this profile.
	#[serde(rename = "features")]
	pub Features: Vec<String>,

	/// The Air sidecar's Cargo feature list (`ReactorIndexing` for desktop
	/// Reactor profiles, empty otherwise).
	#[serde(rename = "airFeatures")]
	pub Air_Features: Vec<String>,

	/// The route preset name (`Bundled`, `WorkerBrowser`, `ServerNode`, ...).
	#[serde(rename = "route")]
	pub Route: String,

	/// The Wind route id (`R14`, `R23`, ...).
	#[serde(rename = "landRoute")]
	pub Land_Route: String,

	/// The canonical shell variant (`Bundled/Workbench`, `Mountain`, ...).
	#[serde(rename = "variant")]
	pub Variant: String,

	/// The bundle variant the `LandBundle*` plan row publishes.
	#[serde(rename = "bundleVariant")]
	pub Bundle_Variant: String,

	/// The product flavour table key (`IWTNMMMMMM`, ...).
	#[serde(rename = "flavor")]
	pub Flavor: String,

	/// The resolved icon variant key (`bundled`, `reactor`, ...).
	#[serde(rename = "icon")]
	pub Icon: String,

	/// The compiled artifact output directory relative to the Land root.
	#[serde(rename = "outDir")]
	pub Out_Directory: String,

	/// The package staging path relative to the package root.
	#[serde(rename = "staging")]
	pub Staging: String,

	/// Whether the profile must carry the `DebugREPL` gate for runtime probes.
	#[serde(rename = "requiresDebugRepl")]
	pub Requires_Debug_REPL: bool,

	/// The `LandBundleMode` value (`bundled` or `modules`).
	#[serde(rename = "bundleMode")]
	pub Bundle_Mode: String,

	/// The canonical build command lines for this profile.
	#[serde(rename = "commands")]
	pub Commands: Vec<String>,

	/// The Cargo compiler profile (`dev` or `release`).
	#[serde(rename = "cargoProfile")]
	pub Cargo_Profile: String,

	/// Whether this is a release build.
	#[serde(rename = "release")]
	pub Release: bool,

	/// The route preset's shell dimension (`Tauri`, `Electron`, `Browser`,
	/// `Node`).
	#[serde(rename = "shell")]
	pub Shell: String,

	/// The route preset name (same as `route`; kept for matrix consumers).
	#[serde(rename = "preset")]
	pub Preset: String,

	/// The package path relative to the package root (same as `staging`).
	#[serde(rename = "packagePath")]
	pub Package_Path: String,

	/// The resolved `LandBundleBuildID` for the base route plan row.
	#[serde(rename = "buildId")]
	pub Build_ID: String,

	/// The pinned toolchain requirements for the profile's build tools.
	#[serde(rename = "toolchain")]
	pub Toolchain: Vec<::Dependency::Toolchain::Row>,
}

/// The resolved build context: the canonical plan plus the pieces the build
/// driver and CLI presenters consume without resolving anything again.
pub struct Context {
	/// The canonical build plan for the requested profile.
	pub Plan: ResolutionPlanRow,

	/// The configured profile entry, or the Route-record entry synthesized for
	/// a generated route profile.
	pub Entry: Profile,

	/// The resolved Route/Variant row, when the profile maps onto the Route
	/// record.
	pub Route: Option<Route_Row>,

	/// The resolved `LandBundle*` Decision row for the base profile.
	pub Decision: Decision_Row,

	/// The canonical resolved environment before shell merging, Node runtime
	/// selection, upstream-test flags and environment-derived tier features.
	pub Environment: BBTreeMap<String, String>,

	/// Whether the profile builds the Rest server tree (`Browser`/`Node`
	/// shells, or a configured web-shaped profile).
	pub Server_Shell: bool,
}

impl Context {
	/// Publish the resolved Route row, Decision row, Cargo features, icon key
	/// and Air features into one build environment. Caller-owned layers (the
	/// shell environment, `--Env`, Node runtime selection, test flags and
	/// environment-derived tier features) stay outside this canonical set.
	pub fn Publish(&self, Environment: &mut BBTreeMap<String, String>) {
		Publish_Resolved(
			&self.Route,
			&self.Decision,
			&self.Plan.Features,
			&self.Plan.Icon,
			&self.Plan.Air_Features,
			Environment,
		);
	}
}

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

/// Resolve the canonical plan for one profile against an already loaded
/// configuration (the `--Config` path and the build CLI use this entry).
///
/// # Errors
///
/// Returns `Enum::Refused` when the profile is unknown or the resolved
/// artifacts disagree with each other.
pub fn With_Configuration(
	LandRoot: &Path,

	Name: &str,

	Overrides: &[(String, String)],

	Configuration: &Configuration::MaintainConfigurationRow,
) -> ErrorResultType<ResolutionPlanRow> {
	Ok(Resolve(LandRoot, Name, Overrides, &[], Configuration)?.Plan)
}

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
pub fn Resolve(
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
fn Resolve_Generated(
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

/// Resolve the canonical build context for a configured profile that has no
/// generated descriptor. The configured entry, Route record, Decision row and
/// shared feature composer remain the owners; this path only unifies them into
/// the same plan shape as a generated profile.
fn Resolve_Custom(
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

/// Load the workspace configuration, or the empty configuration the build CLI
/// uses when no default configuration file exists.
fn Workspace_Configuration(
	LandRoot: &Path,
) -> ErrorResultType<Configuration::MaintainConfigurationRow> {
	let At = LandRoot.join(crate::Configuration::Load::Config_File);

	match crate::Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())
	{
		Ok(Configuration) => Ok(Configuration),

		Err(Cause) if !At.exists() => {
			Ok(Configuration::MaintainConfigurationRow {
				Version: String::new(),

				Workbench: None,

				Features: None,

				Binary: None,

				Profiles: BBTreeMap::new(),

				Templates: None,

				EnvironmentPrefixes: None,

				BuildCommands: None,

				EnvironmentVariables: None,

				CLI: None,
			})
		},

		Err(Cause) => {
			Err(RuntimeErrorEnum::Refused(format!(
				"build plan: Land configuration: {Cause}"
			)))
		},
	}
}

/// Resolve the profile entry a build prints and merges: the configured entry
/// when the file declares it, otherwise the Route-record entry synthesized for
/// a route-only profile.
fn Entry_For(
	LandRoot: &Path,

	Configuration: &Configuration::MaintainConfigurationRow,

	Resolved: &str,

	Route: &Option<Route_Row>,
) -> ErrorResultType<Profile> {
	match (Configuration.Profiles.get(Resolved).cloned(), Route) {
		(Some(Found), _) => Ok(Found),

		(None, Some(Row)) => {
			let mut Environment: BBTreeMap<String, String> = BBTreeMap::new();

			for (Key, Value) in
				crate::Build::Resolution::Route::Output::Environment_Pairs::Fn(
					Row,
				) {
				Environment.insert(Key.to_string(), Value);
			}

			Ok(Profile {
				Description: Some(format!(
					"Route profile for preset {} (single Route record)",
					Row.Preset
				)),

				Workbench: Some(Row.Variant.clone()),

				Environment: Some(Environment),

				Features: None,
			})
		},

		(None, None) => {
			Err(RuntimeErrorEnum::Refused(format!(
				"Profile '{Resolved}' not found. Available profiles: {}; route \
			 profiles: {}",
				Configuration
					.Profiles
					.keys()
					.cloned()
					.collect::<Vec<_>>()
					.join(", "),
				match crate::Build::Resolution::Route::Profile::All_Profiles::Fn(
					LandRoot
				) {
					Ok(Rows) =>
						Rows.iter()
							.map(|Each| Each.Profile.clone())
							.collect::<Vec<_>>()
							.join(", "),

					Err(_) => String::new(),
				}
			)))
		},
	}
}

/// Compose the canonical resolved environment from the plan's resolved pieces.
fn Canonical_Environment(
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

/// Publish the resolved Route row, Decision row, Cargo features, icon key and
/// Air features into one build environment. The one shared projection used by
/// both `Context::Publish` and `Canonical_Environment` so the two never drift.
fn Publish_Resolved(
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

/// The last value one supplied variant environment sets for `Key`.
fn Supplied_Value<'a>(
	Supplied: &'a [(String, String)],

	Key: &str,
) -> Option<&'a str> {
	Supplied
		.iter()
		.rev()
		.find(|(Name, _)| Name == Key)
		.map(|(_, Value)| Value.as_str())
}

/// Render one plan as one pretty-printed JSON object.
///
/// # Errors
///
/// Returns a message when the plan cannot be serialized.
pub fn JSON(Plan: &ResolutionPlanRow) -> Result<String, String> {
	serde_json::to_string_pretty(Plan)
		.map_err(|Cause| format!("build plan JSON: {Cause}"))
}

/// Normalize one override value for comparison with the canonical value.
fn Normalize(Key: &str, Value: &str) -> String {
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

/// The plan-critical environment keys a manual override may not contradict.
const Critical_Keys: &[&str] = &[
	"CargoFeatures",
	"AirFeatures",
	"IconVariant",
	"LAND_REACTOR_INDEXING",
	Common::Domain::Route::Environment::Profile,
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
	Common::Domain::Route::Environment::Route,
	"Variant",
	"Product",
	"Pack",
	"Boot",
	Common::Domain::Route::Environment::Shell,
	Common::Domain::Route::Environment::Workbench,
	Common::Domain::Route::Environment::Compile,
	Common::Domain::Route::Environment::Transport,
	Common::Domain::Route::Environment::ExtensionHost,
];

#[cfg(test)]
mod Tests {
	use std::path::{Path, PathBuf};

	use super::{Fn, JSON, Resolve};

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

		assert_eq!(Plan.Out_Directory, "Target/debug");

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

		assert_eq!(
			Browser.Out_Directory,
			"Element/Rest/Target/Microsoft/VSCode"
		);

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

		assert_eq!(
			Server.Out_Directory,
			"Element/Rest/Target/Microsoft/VSCode"
		);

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

		assert!(
			Fn(
				&Root,
				"debug-bundled-reactor",
				&[(
					String::from("CargoFeatures"),
					String::from("FeatureCore,DevLog"),
				)],
			)
			.is_err(),
			"missing DebugREPL must be refused"
		);

		assert!(
			Fn(
				&Root,
				"debug-bundled-reactor",
				&[(
					String::from("CargoFeatures"),
					String::from("FeatureCore,ReactorBackend,DebugREPL,DevLog"),
				)],
			)
			.is_ok(),
			"matching override is accepted"
		);

		assert!(
			Fn(
				&Root,
				"debug-bundled",
				&[(String::from(crate::Configuration::Profile::CLI::Merge::Flags::Compiler_Key), String::from(crate::Configuration::Profile::CLI::Merge::Flags::Compiler_Default))],
			)
			.is_ok(),
			"non-critical override is ignored"
		);
	}

	/// The JSON document carries the requested camelCase keys.
	#[test]
	fn RendersCamelCaseJSON() {
		let Plan =
			Fn(&Root(), "debug-bundled", &[]).expect("debug-bundled plan");

		let Text = JSON(&Plan).expect("serialize");

		let Value: serde_json::Value =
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
			"toolchain",
		] {
			assert!(Value.get(Key).is_some(), "missing JSON key {Key}");
		}

		assert_eq!(Value["profile"], "debug-bundled");

		assert_eq!(Value["requiresDebugRepl"], true);

		assert_eq!(Value["features"][0], "FeatureCore");
	}

	/// Generated `-reactor` variations and configured aliases resolve through
	/// the same canonical plan instead of the declared-profile table.
	#[test]
	fn ResolvesGeneratedVariationsAndAliases() {
		let Root = Root();

		let Variation =
			Fn(&Root, "debug-reactor", &[]).expect("debug-reactor plan");

		assert_eq!(Variation.Profile, "debug-reactor");

		assert_eq!(Variation.Base, "debug");

		assert!(Variation.Reactor);

		assert_eq!(
			Variation.Features,
			vec![
				"FeatureCore".to_string(),
				"ReactorBackend".to_string(),
				"DebugREPL".to_string(),
				"DevLog".to_string(),
			]
		);

		assert_eq!(Variation.Air_Features, vec!["ReactorIndexing".to_string()]);

		assert_eq!(Variation.Icon, "reactor");

		assert_eq!(Variation.Staging, "Sidecar/Reactor/debug-reactor");

		assert_eq!(Variation.Route, "Sidecar");

		let Alias = Fn(&Root, "dm", &[]).expect("dm alias plan");

		assert_eq!(Alias.Profile, "debug-mountain");

		assert_eq!(Alias.Base, "debug-mountain");

		assert_eq!(Alias.Icon, "rustonly");
	}

	/// The resolved context carries the profile entry, Route row, Decision row
	/// and canonical environment the build driver publishes without resolving
	/// them again.
	#[test]
	fn ResolveReturnsContextForGeneratedVariation() {
		let Root = Root();

		let Configuration =
			crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
				.expect("workspace configuration");

		let Context =
			Resolve(&Root, "debug-bundled-reactor", &[], &[], &Configuration)
				.expect("debug-bundled-reactor context");

		assert_eq!(Context.Plan.Profile, "debug-bundled-reactor");

		assert_eq!(
			Context.Entry.Workbench.as_deref(),
			Some("Bundled/Workbench")
		);

		assert!(Context.Route.is_some());

		assert_eq!(Context.Decision.BuildID, Context.Plan.Build_ID);

		assert_eq!(
			Context.Environment.get("CargoFeatures").map(String::as_str),
			Some("FeatureCore,ReactorBackend,DebugREPL,DevLog")
		);

		assert_eq!(
			Context.Environment.get("IconVariant").map(String::as_str),
			Some("reactor")
		);

		assert_eq!(
			Context.Environment.get("AirFeatures").map(String::as_str),
			Some("ReactorIndexing")
		);

		assert_eq!(
			Context.Environment.get("LandBundleMode").map(String::as_str),
			Some("bundled")
		);

		assert!(!Context.Server_Shell);
	}

	/// A configured profile without a generated descriptor resolves through
	/// the same plan shape from the configured entry and shared composer.
	#[test]
	fn ResolvesCustomConfiguredProfile() {
		let Root = Root();

		let mut Configuration =
			crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
				.expect("workspace configuration");

		Configuration.Profiles.insert(
			String::from("custom-plan-profile"),
			crate::Configuration::Profile::ConfigurationProfileRow {
				Description: Some(String::from("custom profile")),

				Workbench: Some(String::from("Mountain")),

				Environment: Some(BBTreeMap::new()),

				Features: None,
			},
		);

		let Context =
			Resolve(&Root, "custom-plan-profile", &[], &[], &Configuration)
				.expect("custom profile plan");

		assert_eq!(Context.Plan.Profile, "custom-plan-profile");

		assert_eq!(Context.Plan.Base, "custom-plan-profile");

		assert!(!Context.Plan.Reactor);

		assert_eq!(Context.Plan.Features, vec!["FeatureCore".to_string()]);

		assert_eq!(Context.Plan.Out_Directory, "Target/debug");

		assert_eq!(Context.Plan.Shell, "Tauri");

		assert_eq!(Context.Plan.Route, "custom-plan-profile");

		assert_eq!(
			Context.Plan.Staging,
			"custom-plan-profile/Default/custom-plan-profile"
		);
	}

	/// An unknown profile is refused with the build CLI's available-profile
	/// message.
	#[test]
	fn RefusesUnknownProfileWithBuildMessage() {
		let Error = Fn(&Root(), "no-such-profile", &[])
			.expect_err("unknown profile must be refused");

		let Text = Error.to_string();

		assert!(
			Text.contains("Profile 'no-such-profile' not found."),
			"{Text}"
		);
	}

	/// The build driver, ShowProfile, Resolve and Plan delegate to the one
	/// resolver instead of resolving aliases, routes, features or Decision rows
	/// separately; Run and ValidateProfile do too.
	#[test]
	fn CLIDelegatesToPlan() {
		let Source = Root().join(
			"Element/Maintain/Configuration/Source/Build/Driver/CLI/Resolve",
		);

		let Build = std::fs::read_to_string(Source.join("Build.rs"))
			.expect("read Build.rs");

		assert!(Build.contains("Build::Resolution::Plan::Resolve"));

		for Duplicate in [
			"Profile_Descriptor::Apply",
			"Cargo_Features::Fn(",
			"Cargo_Features::Air_Features",
			"Decision::Resolve::Fn",
			"For_Profile::Fn",
			"Route::Output::Environment_Pairs::Fn",
		] {
			assert!(
				!Build.contains(Duplicate),
				"Build.rs must not resolve {Duplicate} separately"
			);
		}

		let Show = std::fs::read_to_string(Source.join("Route_Show.rs"))
			.expect("read Route_Show.rs");

		assert!(Show.contains("Build::Resolution::Plan::Resolve"));

		assert!(!Show.contains("Inspect::Show::Fn"));

		let Dispatch = std::fs::read_to_string(Source.join("Dispatch.rs"))
			.expect("read Dispatch.rs");

		assert!(Dispatch.contains("Command.Selection()"));

		assert!(Dispatch.contains("Inspect::Dispatch::Fn"));

		assert!(Dispatch.contains("Mode::Build"));

		assert!(!Dispatch.contains("Plan::Resolve"));

		assert!(!Dispatch.contains("Inspect::Show::Fn"));

		assert!(!Dispatch.contains("Inspect::Resolve::With_Format"));

		assert!(!Dispatch.contains("Inspect::Validate::From_Plan"));

		assert!(!Dispatch.contains("Inspect::Validate::Fn"));

		let Shared_Dispatch = std::fs::read_to_string(
			Root().join(
				"Element/Maintain/Configuration/Source/Configuration/Profile/CLI/Inspect/Dispatch.rs",
			),
		)
		.expect("read shared Inspect Dispatch.rs");

		assert!(Shared_Dispatch.contains("Route_Show::Fn"));

		assert!(Shared_Dispatch.contains("Route_Show::Resolve"));

		assert!(Shared_Dispatch.contains("Plan::Resolve"));

		assert!(Shared_Dispatch.contains("Inspect::Show::From_Plan"));

		assert!(Shared_Dispatch.contains("Inspect::Validate::From_Plan"));

		assert!(
			Shared_Dispatch.contains("Inspect::Resolve::With_Format_From_Plan")
		);

		assert!(!Shared_Dispatch.contains("Inspect::Show::Fn"));

		assert!(!Shared_Dispatch.contains("Inspect::Validate::Fn"));

		let Run =
			Root().join("Element/Maintain/Configuration/Source/Run/Setup/CLI");

		let Launch = std::fs::read_to_string(Run.join("Launch/Run.rs"))
			.expect("read Launch/Run.rs");

		assert!(Launch.contains("Build::Resolution::Plan::Resolve"));

		assert!(Launch.contains("Prepare::Publish"));

		for Duplicate in [
			"Merge::Alias::Fn",
			"Profile_Descriptor::Apply",
			"Decision::Resolve::Fn",
			"For_Profile::Fn",
			"Route::Output::Environment_Pairs::Fn",
			"Cargo_Features::Fn(",
		] {
			assert!(
				!Launch.contains(Duplicate),
				"Launch/Run.rs must not resolve {Duplicate} separately"
			);
		}

		let Run_Dispatch =
			std::fs::read_to_string(Run.join("Resolve/Dispatch.rs"))
				.expect("read Run Resolve/Dispatch.rs");

		assert!(Run_Dispatch.contains("Command.Selection()"));

		assert!(Run_Dispatch.contains("Inspect::Dispatch::Fn"));

		assert!(Run_Dispatch.contains("Mode::Run"));

		assert!(!Run_Dispatch.contains("Build::Resolution::Plan::Resolve"));

		assert!(!Run_Dispatch.contains("Inspect::Show::From_Plan"));

		assert!(!Run_Dispatch.contains("Inspect::Validate::From_Plan"));

		assert!(
			!Run_Dispatch.contains("Inspect::Resolve::With_Format_From_Plan")
		);

		assert!(!Run_Dispatch.contains("Inspect::Show::Fn"));

		assert!(!Run_Dispatch.contains("Inspect::Validate::Fn"));

		assert!(!Run_Dispatch.contains("Inspect::Resolve::With_Format("));


		for Leaf in [
			"Configuration/Profile/CLI/Inspect/Show.rs",
			"Configuration/Profile/CLI/Inspect/Validate.rs",
			"Configuration/Profile/CLI/Inspect/Resolve/Model.rs",
		] {
			let Source = std::fs::read_to_string(
				Root().join("Element/Maintain/Configuration/Source").join(Leaf),
			)
			.unwrap_or_else(|_| panic!("read {Leaf}"));

			assert!(
				!Source.contains("Merge::Alias::Fn"),
				"{Leaf} must not resolve a profile alias separately"
			);

			assert!(
				!Source.contains("Config.Profiles.get"),
				"{Leaf} must not resolve a profile entry separately"
			);
		}
	}
}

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
