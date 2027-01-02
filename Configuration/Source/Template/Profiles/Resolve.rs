//! # Template::Profiles::Resolve: resolve every route profile's environment

/// One route profile with its Cargo profile, real Cargo features and resolved
/// environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
	pub Name: String,

	pub Base: String,

	pub Reactor: bool,

	pub Cargo_Profile: String,

	pub Preset: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Preset_Compile: String,

	pub LandRoute: String,

	pub Variant: String,

	pub Pack: String,

	pub Boot: bool,

	pub Product: String,

	pub Flavor: String,

	pub Icon: String,

	pub Route_Features: Vec<&'static str>,

	pub DevLog: bool,

	pub Features: Vec<String>,

	/// The Cargo package the generated alias builds: `Mountain` for the Tauri
	/// shell and the legacy Electron-compat shell labels (both Tauri-built),
	/// and `Rest` for the Rest-kind Browser/Node shells.
	pub Alias_Package: String,

	/// The features the generated alias passes to `Alias_Package`. Rest-kind
	/// profiles keep only the features Rest declares (`RestReactorBuild` for a
	/// Reactor variation); every other profile passes its full feature list.
	pub Alias_Features: Vec<String>,

	pub Environment: BBTreeMap<String, String>,
}

/// Resolve every route profile named by the authored pairings.
///
/// # Errors
///
/// Returns an error when the route table or configuration cannot be read, a
/// route profile has no authored pairing, an authored pairing names no route
/// profile, or one profile's environment cannot be resolved.
pub fn All(
	LandRoot: &Path,

	Config: &Configuration::MaintainConfigurationRow,

	Pairings: &BBTreeMap<String, Pairing>,
) -> Result<Vec<Resolved>, String> {
	let Rows = M!((All_Profiles(LandRoot)) |> Context("route profiles"))?;

	let mut Out: Vec<Resolved> = Vec::new();

	for Row in &Rows {
		let Pairing = Pairings.get(&Row.Profile).ok_or_else(|| {
			format!(
				"{}: route profile {} has no [pair.{}] entry",
				SourcePath, Row.Profile, Row.Profile
			)
		})?;

		// Every authored route pairing generates two separate builds: the
		// unchanged base profile and its `-reactor` variation. Both are first
		// class generated profiles with their own config, alias and pairing.
		Out.push(One(LandRoot, Config, Row, &Pairing.Cargo_Profile, false)?);

		Out.push(One(LandRoot, Config, Row, &Pairing.Cargo_Profile, true)?);
	}

	for Name in Pairings.keys() {
		if !Rows.iter().any(|Row| Row.Profile == *Name) {
			return Err(format!(
				"{}: [pair.{Name}] names no route profile",
				SourcePath
			));
		}
	}

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Ok(Out)
}

/// Resolve one route profile's Cargo profile and environment.
fn One(
	LandRoot: &Path,

	Config: &Configuration::MaintainConfigurationRow,

	Row: &Route_Row,

	Cargo_Profile: &str,

	Reactor: bool,
) -> Result<Resolved, String> {
	let Route_Environment: BBTreeMap<String, String> =
		Route_Environment_Pairs(Row)
			.into_iter()
			.map(|(Key, Value)| (Key.to_string(), Value))
			.collect();

	let Entry =
		Config.Profiles.get(&Row.Profile).cloned().unwrap_or_else(|| {
			Profile_Entry {
				Description: Some(format!(
					"Route profile for preset {} (single Route record)",
					Row.Preset
				)),

				Workbench: Some(Row.Variant.clone()),

				Environment: Some(Route_Environment.clone()),

				Features: None,
			}
		});

	let Profile_Environment = Dual(&Entry, Config, false, &[], Relevant);

	let Base = Resolve_Map(
		LandRoot,
		crate::Configuration::Profile::Kind::Is_Release(
			&Row.Profile,
			Profile_Environment
				.get(Hosted::Environment::Typed::NODE_ENV)
				.map(String::as_str),
		),
		|_| false,
	)
	.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?;

	let mut Environment: BBTreeMap<String, String> = Base.into_iter().collect();

	Environment.extend(Profile_Environment);

	for (Key, Value) in Route_Environment_Pairs(Row) {
		Environment.insert(Key.to_string(), Value);
	}

	crate::Configuration::Profile::CLI::Merge::Flags::Default_Compiler(&mut Environment);

	Featureless_Defaults(
		&Row.Profile,
		Entry.Features.is_some(),
		&mut Environment,
	);

	let Decision = Decision_Resolve(&Row.Profile, Some(Row), &Environment)
		.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?;

	for (Key, Value) in Decision_Environment_Pairs(&Decision) {
		Environment.insert(Key.to_string(), Value);
	}

	// The base profile keeps its original route features. Its `-reactor`
	// variation prepends the Reactor/Proactor umbrella so the alias, pairings
	// manifest and environment carry one canonical feature order. The shared
	// composer is the same one `Maintain Build` reads, so the generated matrix
	// cannot drift from the build's resolved feature list.
	let Features = crate::Build::Resolution::Route::Output::Cargo_Features::Fn(
		LandRoot,
		&Row.Profile,
		Some(Row.Preset.as_str()),
		Reactor,
		None,
	)
	.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?;

	let Rest_Kind =
		crate::Build::Resolution::Route::Preset::Is_Server_Shell::Fn(
			LandRoot,
			&Row.Preset,
		)
		.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?;

	// The Air sidecar is a separate binary, so its feature selection cannot
	// ride on Mountain's Cargo feature list. Publish it through the profile's
	// resolved environment from the same pure projection the build driver
	// reads: desktop `-reactor` profiles select `ReactorIndexing`, Rest-kind
	// and base profiles leave Air on its legacy path.
	let Air_Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::Air_Features(
			Reactor, Rest_Kind, None,
		);

	let Alias_Package = match Rest_Kind {
		true => "Rest",

		false => "Mountain",
	}
	.to_string();

	let Alias_Features = match Rest_Kind {
		true => {
			crate::Build::Resolution::Route::Output::Cargo_Features::Rest_Features(
				LandRoot, &Features,
			)
			.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?
		},

		false => Features.clone(),
	};

	if Reactor {
		let Joined = Features.join(",");

		let IconVariant = ::Icon::Variant::IconVariant::Of_Features(&Joined)
			.unwrap_or(::Icon::Variant::IconVariant::Default);

		Environment.insert(String::from("CargoFeatures"), Joined);

		if IconVariant != ::Icon::Variant::IconVariant::Default {
			Environment.insert(
				String::from("IconVariant"),
				IconVariant.Key().to_string(),
			);
		}
	}

	if !Air_Features.is_empty() {
		Environment.insert(String::from("AirFeatures"), Air_Features.join(","));

		// The Air daemon reads the same runtime gate when it is started from
		// the generated profile environment; Mountain's sidecar spawn also
		// publishes it from the compiled ReactorBackend plan.
		Environment
			.insert(String::from("LAND_REACTOR_INDEXING"), String::from("1"));
	}

	let Preset_Row = crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
		LandRoot,
		&Row.Preset,
	)
	.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?
	.ok_or_else(|| {
		format!(
			"profile {}: preset `{}` is missing from the Route record",
			Row.Profile, Row.Preset
		)
	})?;

	// The profile's own extension host is part of its resolved environment so
	// a host that refuses or gates the route receives the preset's declared
	// host instead of falling back to the `CocoonNode` default. `GroveWASM`
	// profiles now launch the Grove WASM extension host via the
	// `ExtensionHostGrove` feature in Mountain.
	Environment.insert(
		String::from(Common::Domain::Route::Environment::ExtensionHost),
		Preset_Row.ExtensionHost.clone(),
	);

	// The full route manifest travels with the profile environment so Wind's
	// `ResolveRoute(process.env)` (and Sky's build-time `BakedRoute`) reads the
	// preset's own dimensions instead of reconstructing them from the shared
	// `LandRoute` id. The R-id catalog shape is lossy: R3 is both `Sidecar`
	// (TauriIPC) and `VinegRPC`/`VinegRPCWeb`, and R5 is both `Static/TauriIPC`
	// and the `IPC` preset (`Bundled/TauriChannel`) (`ServerNode` resolves to
	// the wired pure Node server route R1; R33 is `Headless` only). Without
	// these fields a `debug-vine-grpc` build resolved `Transport=TauriIPC` and
	// never selected the gRPC renderer bridge.
	Environment.insert(
		String::from(Common::Domain::Route::Environment::Shell),
		Preset_Row.Shell.clone(),
	);

	Environment.insert(
		String::from(Common::Domain::Route::Environment::Workbench),
		Preset_Row.Workbench.clone(),
	);

	Environment.insert(
		String::from(Common::Domain::Route::Environment::Transport),
		Preset_Row.Transport.clone(),
	);

	Environment.insert(
		String::from(Common::Domain::Route::Environment::Compile),
		Preset_Row.Compile.clone(),
	);

	Environment.insert(
		String::from(Common::Domain::Route::Environment::Profile),
		Row.Profile.clone(),
	);

	// Route-conditioned capability policy: the baked `Tier<Capability>` values
	// of the stock ServerNode extension host, the stock ServerWS server
	// transport and the Vine gRPC relay follow the resolved route dimensions,
	// so the generated profile environment agrees with the FeatureCore snapshot
	// and the runtime tier resolver applies the same route-conditioned values.
	for (Key, Value) in crate::FeatureCore::RoutePolicy::Environment_Pairs(
		&Preset_Row.ExtensionHost,
		&Preset_Row.Transport,
	) {
		Environment.insert(Key.to_string(), Value.to_string());
	}

	let Route_Feature_List =
		Route_Features::Fn(LandRoot, Some(Row.Preset.as_str()))
			.map_err(|Cause| format!("profile {}: {Cause}", Row.Profile))?;

	let Icon = ::Icon::Variant::IconVariant::Of_Environment(&Environment)
		.Key()
		.to_string();

	Ok(Resolved {
		Name: match Reactor {
			true => {
				format!("{}{}", Row.Profile, Route_Features::Reactor_Suffix)
			},

			false => Row.Profile.clone(),
		},

		Base: Row.Profile.clone(),

		Reactor,

		Cargo_Profile: Cargo_Profile.to_string(),

		Preset: Row.Preset.clone(),

		Shell: Preset_Row.Shell,

		Workbench: Preset_Row.Workbench,

		ExtensionHost: Preset_Row.ExtensionHost,

		Transport: Preset_Row.Transport,

		Preset_Compile: Preset_Row.Compile,

		LandRoute: Row.LandRoute.clone(),

		Variant: Row.Variant.clone(),

		Pack: Row.Pack.clone(),

		Boot: Row.Boot,

		Product: Row.Rest.clone(),

		Flavor: Environment.get("ProductFlavor").cloned().unwrap_or_default(),

		Icon,

		Route_Features: Route_Feature_List,

		DevLog: Route_Features::DevLog(&Row.Profile),

		Features,

		Alias_Package,

		Alias_Features,

		Environment,
	})
}

/// Validates one Resolved row: Name is required.
pub fn Validate_Resolved(Body: &Resolved) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("ConfigurationResolved: Name is required"));
	}

	Ok(())
}

// Canonical ConfigurationResolved Container kind (`Body = Resolved`).
Common::Define_Notice_Kind!(
	ResolvedKind,
	"ConfigurationResolved",
	Resolved,
	Columns = [
		"Name",
		"Base",
		"Reactor",
		"Cargo_Profile",
		"Preset",
		"Shell",
		"Workbench",
		"ExtensionHost",
		"Transport",
		"Preset_Compile",
		"LandRoute",
		"Variant",
		"Pack",
		"Boot",
		"Product",
		"Flavor",
		"Icon",
		"Route_Features",
		"DevLog",
		"Features",
		"Alias_Package",
		"Alias_Features",
		"Environment"
	],
	Validate = Validate_Resolved
);

/// Canonical Container row for one Resolved.
pub type ResolvedContainer = Common::Notice::Row<ResolvedKind>;

impl Resolved {
	/// Wraps this Resolved row as one canonical Container row.
	pub fn As_Container(&self) -> ResolvedContainer {
		ResolvedContainer::From_Body(
			format!("ConfigurationResolved:{}", self.Name),
			self.clone(),
		)
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Compositional::Environment::Resolve::Resolve_Map::Fn as Resolve_Map;

use crate::{
	Build::{
		Contract::Decision::{
			Environment_Pairs::Fn as Decision_Environment_Pairs,
			Resolve::Fn as Decision_Resolve,
		},
		Driver::CLI::Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Relevant::Fn as Relevant,
		},
		Resolution::Route::{
			Output::{
				Environment_Pairs::Fn as Route_Environment_Pairs,
				Features as Route_Features,
			},
			Profile::All_Profiles::Fn as All_Profiles,
			Table::Route_Row::TableRoute_Row as Route_Row,
		},
	},
	Configuration,
	Configuration::Profile::{
		CLI::Merge::Dual::Fn as Dual,
		ConfigurationProfileRow as Profile_Entry,
	},
};
use super::Source::{Pairing, SourcePath};
