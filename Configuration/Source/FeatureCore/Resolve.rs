//! # FeatureCore::Resolve: resolve every profile/flavor into one FeatureSnapshot
//!
//! ## Contract
//!
//! - `Snapshot(&Template::Profiles::Resolve::Resolved) -> FeatureSnapshot`: the
//!   pure resolution of one generated profile/flavor: every capability value
//!   (environment `Tier<Name>` or the registry default), the derived tier/flag
//!   features, the merged Cargo feature list, the build-time defines, one
//!   `SnapshotFeature` row per registry feature (enabled, availability,
//!   strategy, implementation, reason) and one `ConformanceHook` per enabled
//!   feature.
//! - Descriptor labels (`Shell`, `Workbench`, `Transport`, `Variant`) are
//!   copied from the profile preset unchanged for compatibility. The four
//!   Electron-labeled profiles are Tauri-built legacy Electron-compat shims;
//!   their snapshots carry `Model::Electron_Compatibility` in `Classification`,
//!   and no profile runs Electron.
//! - `All(Root) -> Result<Vec<FeatureSnapshot>, String>`: loads the same
//!   authored profile sources `Template::Profiles::Resolve::All` uses and maps
//!   every resolved profile through `Snapshot`, so all 96 profiles (base and
//!   `-reactor`) route through one core.
//! - `Available(Row, Profile, Capabilities)`: pure availability predicate over
//!   the row's hosts/workbenches/extension hosts/transports/tiers/profiles/
//!   flavors and reactor policy.
//!
//! ## Limits
//!
//! - Does not read files itself; `All` delegates to the existing profile
//!   resolver and never keeps a second profile table.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::{
	Model::{
		self,
		Availability,
		CapabilityRow,
		FeatureRow,
		FeatureSnapshot,
		Policy,
		SnapshotFeature,
		Strategy,
	},
	Registry,
};

/// Resolve every generated profile through the one core.
///
/// # Errors
///
/// Returns a message naming the source when configuration, pairings or a
/// profile environment cannot be resolved.
pub fn All(Root: &Path) -> Result<Vec<FeatureSnapshot>, String> {
	let Config =
		crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
			.map_err(|Each| format!("Land configuration: {Each}"))?;

	let Pairings = crate::Template::Profiles::Source::Fn(Root)
		.map_err(|Each| format!("route pairings: {Each}"))?;

	let Resolved =
		crate::Template::Profiles::Resolve::All(Root, &Config, &Pairings)
			.map_err(|Each| format!("route profiles: {Each}"))?;

	Ok(Resolved.iter().map(Snapshot).collect())
}

/// Whether one registry feature row is available in one profile/flavor.
pub fn Available(
	Row: &FeatureRow,

	Profile: &crate::Template::Profiles::Resolve::Resolved,

	Capabilities: &BBTreeMap<String, String>,
) -> bool {
	if matches!(Row.Policy, Policy::Reactor | Policy::ReactorUmbrella)
		&& !Profile.Reactor
	{
		return false;
	}

	if !Row.Hosts.is_empty()
		&& !Row.Hosts.iter().any(|Each| *Each == Profile.Shell)
	{
		return false;
	}

	if !Row.Workbenches.is_empty()
		&& !Row.Workbenches.iter().any(|Each| *Each == Profile.Workbench)
	{
		return false;
	}

	if !Row.ExtensionHosts.is_empty()
		&& !Row.ExtensionHosts.iter().any(|Each| *Each == Profile.ExtensionHost)
	{
		return false;
	}

	if !Row.Transports.is_empty()
		&& !Row.Transports.iter().any(|Each| *Each == Profile.Transport)
	{
		return false;
	}

	if !Row.Profiles.is_empty()
		&& !Row.Profiles.iter().any(|Each| *Each == Profile.Base)
	{
		return false;
	}

	if !Row.Flavors.is_empty()
		&& !Row.Flavors.iter().any(|Each| *Each == Profile.Flavor)
	{
		return false;
	}

	for Requirement in Row.Tiers {
		match Requirement.split_once('=') {
			Some((Capability, Value)) => {
				if Capabilities.get(Capability).map(String::as_str)
					!= Some(Value)
				{
					return false;
				}
			},

			None => return false,
		}
	}

	true
}

/// The resolved capability values of one profile (environment `Tier<Name>` or
/// the registry default).
pub fn Capabilities_Of(
	Profile: &crate::Template::Profiles::Resolve::Resolved,
) -> BBTreeMap<String, String> {
	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	for Row in Registry::Capability::Capabilities::Fn() {
		let Key = format!("Tier{}", Row.Name);

		let Value = Profile
			.Environment
			.get(&Key)
			.cloned()
			.unwrap_or_else(|| Row.Default.to_string());

		Out.insert(Row.Name.to_string(), Value);
	}

	// Route-conditioned capability policy: stock ServerNode extension host,
	// stock ServerWS server transport and the Vine gRPC relay resolve only on
	// routes that select them; every other route resolves typed Disabled.
	super::RoutePolicy::Apply_Capabilities(
		&mut Out,
		&Profile.ExtensionHost,
		&Profile.Transport,
	);

	Out
}

/// Resolve one generated profile/flavor into its feature snapshot.
pub fn Snapshot(
	Profile: &crate::Template::Profiles::Resolve::Resolved,
) -> FeatureSnapshot {
	let Capabilities = Capabilities_Of(Profile);

	let Derived: Vec<String> = Registry::Tier::Feature_Of::Fn(|Key| {
		Profile.Environment.get(Key).map(String::as_str)
	})
	.into_iter()
	.map(str::to_string)
	.collect();

	// Expand every raw Cargo feature through its registry `Requires` closure:
	// `FeatureCore` expands into the five route gates and `ReactorBackend`
	// into its umbrella members, exactly what Cargo compiles when those
	// features are enabled. This is the one place both non-reactor and reactor
	// plans route through the same core.
	let CargoFeatures: Vec<String> = Effective_Features(Profile);

	let mut Defines: BBTreeMap<String, String> = BBTreeMap::new();

	for (Name, Value) in &Capabilities {
		Defines.insert(format!("__LandTier_{Name}__"), Value.clone());
	}

	Defines.insert(
		String::from("__LandReactorBackend__"),
		Profile.Reactor.to_string(),
	);

	let mut Features: Vec<SnapshotFeature> = Vec::new();

	let mut Conformance: Vec<Model::ConformanceHook> = Vec::new();

	for Row in Registry::Feature::Features::Fn() {
		// Generated profiles never pass `--no-default-features`: Cargo's
		// `default` members compile in every build, so a `Policy::Default` row
		// is enabled even when the profile's composed feature list names only
		// `FeatureCore`/`ReactorBackend`/`DevLog`.
		let Enabled = Row.Policy == Policy::Default
			|| CargoFeatures.iter().any(|Each| Each == Row.ID);

		// A route gate's availability reflects the profile's flavor: the
		// preset-derived active route branches (`Profile.Route_Features`),
		// never compile-time omission (all five gates compile under
		// `FeatureCore`).
		let Active = match Row.Policy {
			Policy::Route => {
				Profile.Route_Features.iter().any(|Each| *Each == Row.ID)
			},

			_ => Available(Row, Profile, &Capabilities),
		};

		let (Availability, Reason) = match (Enabled, Active) {
			(true, true) => (Availability_Of(Row), String::from("enabled")),

			(true, false) => {
				(
					Availability::Unavailable,
					String::from(
						"enabled under FeatureCore; route branch inactive for this profile flavor",
					),
				)
			},

			(false, true) => {
				(
					Availability::Unavailable,
					match Row.Policy {
						Policy::Default => {
							String::from(
								"default member not selected by this profile's feature list",
							)
						},

						_ => {
							String::from(
								"available opt-in; not selected by this profile",
							)
						},
					},
				)
			},

			(false, false) => {
				(
					Availability::Unavailable,
					String::from("not available for this profile/flavor"),
				)
			},
		};

		let Implementation = match Enabled {
			true => {
				match Availability {
					Availability::Reactor => Row.Reactor.to_string(),

					_ => Row.NonReactor.to_string(),
				}
			},

			false => String::new(),
		};

		Features.push(SnapshotFeature {
			ID: Row.ID.to_string(),
			Owner: Row.Owner.to_string(),
			Enabled,
			Reachable: Enabled || Active,
			Strategy: Row.Strategy,
			Availability,
			Implementation,
			Reason,
		});

		if Enabled {
			Conformance.push(Model::ConformanceHook {
				Feature: Row.ID.to_string(),
				Family: Row.TestHooks.join(","),
				Availability,
				NonReactor: Row.NonReactor.to_string(),
				Reactor: Row.Reactor.to_string(),
			});
		}
	}

	FeatureSnapshot {
		Schema: super::Contract::SnapshotSchema.to_string(),

		Profile: Profile.Name.clone(),

		Base: Profile.Base.clone(),

		Flavor: Profile.Flavor.clone(),

		Shell: Profile.Shell.clone(),

		Workbench: Profile.Workbench.clone(),

		ExtensionHost: Profile.ExtensionHost.clone(),

		Transport: Profile.Transport.clone(),

		Classification: match Profile.Shell.as_str() {
			"Electron" => Model::Electron_Compatibility.to_string(),

			_ => String::new(),
		},

		Reactor: Profile.Reactor,

		CargoProfile: Profile.Cargo_Profile.clone(),

		CargoFeatures,

		ProfileFeatures: Profile.Features.clone(),

		DerivedFeatures: Derived,

		Capabilities,

		Defines,

		Features,

		Conformance,
	}
}

/// The effective Cargo features one profile compiles: the owning crate's
/// `default` members (generated profiles never pass `--no-default-features`),
/// every raw profile feature, tier/flag-derived feature and the Air sidecar's
/// `AirFeatures` projection (`ReactorIndexing` for desktop `-reactor`
/// profiles), each expanded through the registry `Requires` closure
/// (`FeatureCore` -> five route gates, `ReactorBackend` -> its umbrella
/// members).
pub fn Effective_Features(
	Profile: &crate::Template::Profiles::Resolve::Resolved,
) -> Vec<String> {
	let Derived = Registry::Tier::Feature_Of::Fn(|Key| {
		Profile.Environment.get(Key).map(String::as_str)
	});

	// Air is a separate sidecar binary, so its selected features travel in
	// the profile's `AirFeatures` environment key rather than in Mountain's
	// `Features` list. Read that projection when the generator published it;
	// fall back to the same pure composer for hand-built profile snapshots.
	let Air_Features:Vec<String> = match Profile.Environment.get("AirFeatures")

	{
		Some(Value) => Value
			.split(',')
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.map(str::to_string)
			.collect(),

		None => {
			crate::Build::Resolution::Route::Output::Cargo_Features::Air_Features(
				Profile.Reactor,

				crate::Build::Resolution::Route::Output::Features::Is_Rest_Shell(
					&Profile.Shell,
				),

				None,
			)
		},
	};

	let Defaults = Registry::Feature::Features::Fn()
		.iter()
		.filter(|Each| Each.Policy == Policy::Default)
		.map(|Each| Each.ID);

	Expand_Features(
		Defaults
			.chain(Profile.Features.iter().map(String::as_str))
			.chain(Derived.into_iter())
			.chain(Air_Features.iter().map(String::as_str)),
	)
}

/// Expand a sequence of raw features through the registry `Requires` closure.
pub fn Expand_Features<'a>(
	Features: impl Iterator<Item = &'a str>,
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Feature in Features {
		Expand(Feature, &mut Out);
	}

	Out
}

/// Append `ID` and every registered feature it requires (recursively) to
/// `Out` unless already present.
fn Expand(ID: &str, Out: &mut Vec<String>) {
	if Out.iter().any(|Each| Each == ID) {
		return;
	}

	Out.push(ID.to_string());

	if let Some(Row) = Registry::Feature::Find::Fn(ID) {
		for Requirement in Row.Requires {
			if Registry::Feature::Find::Fn(Requirement).is_some() {
				Expand(Requirement, Out);
			}
		}
	}
}

/// The availability state of an enabled non-reactor feature selected by its
/// strategy.
fn Strategy_Availability(Strategy: Strategy) -> Availability {
	match Strategy {
		Strategy::UpstreamTypeScriptShim => Availability::UpstreamShim,

		Strategy::RustNativeHostBoundary
		| Strategy::RustNativePerformance
		| Strategy::TauriCommand
		| Strategy::OS => Availability::Native,

		Strategy::Cocoon => Availability::Cocoon,

		Strategy::Extension => Availability::Extension,
	}
}

/// The availability state of an enabled feature row on its active path:
/// reactor features report `Reactor`; other features follow their strategy.
/// Shared by profile resolution and the generated `FeatureDef` rows so the
/// runtime snapshot resolver never re-derives it in Mountain.
pub fn Availability_Of(Row: &FeatureRow) -> Availability {
	match Is_Reactor_Feature(Row) {
		true => Availability::Reactor,

		false => Strategy_Availability(Row.Strategy),
	}
}

/// The implementation an enabled feature row runs on its active path:
/// reactor features use the reactor implementation, other features the
/// non-reactor implementation. Shared with the generated `FeatureDef` rows.
pub fn Implementation_Of(Row: &FeatureRow) -> &'static str {
	match Availability_Of(Row) {
		Availability::Reactor => Row.Reactor,

		_ => Row.NonReactor,
	}
}

/// Whether one registry feature row is a reactor-slice feature (its Reactor
/// implementation is a compiled Cargo feature rather than the non-reactor
/// path).
pub fn Is_Reactor_Feature(Row: &FeatureRow) -> bool {
	matches!(
		Row.Policy,
		Policy::Reactor | Policy::ReactorUmbrella | Policy::BuildOnly
	) || Row.Domain == "Reactor"
}

/// Whether one capability row is declared (helper for callers holding only a
/// name).
pub fn Has_Capability(Name: &str) -> bool {
	Registry::Capability::Find::Fn(Name).is_some()
}

/// The allowed values of one capability, or an empty list when unknown.
pub fn Capability_Values(Row: &CapabilityRow) -> Vec<String> {
	Row.Values.iter().map(|Each| (*Each).to_string()).collect()
}
