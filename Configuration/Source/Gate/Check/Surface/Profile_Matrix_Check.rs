//! # Gate::Check::Surface::Internal::Profile_Matrix_Check: every generated route profile resolves to a buildable combination
//!
//! ## Contract
//!
//! - `Fn`: validate the canonical generated descriptor table
//!   (`Build::Resolution::Profile_Descriptor::All`) through the single pure
//!   invariant module (`Profile_Descriptor::Invariants`) and the build facts it
//!   names:
//!   - every intrinsic predicate and the whole-matrix coverage check (unique
//!     names, base/reactor pairs, name/base/reactor/icon agreement, canonical
//!     feature composition, route gates vs Shell/Workbench/ExtensionHost/
//!     Transport, Tauri/Electron/Browser/Node host mapping, Rest-kind reactor
//!     `RestReactorBuild`);
//!   - every feature named by a descriptor is declared by its owning crate:
//!     `RestReactorBuild` by `Element/Rest/Cargo.toml` and only for a Rest-kind
//!     (`Browser`/`Node` shell) `-reactor` variation, every other feature by
//!     `Element/Mountain/Cargo.toml`;
//!   - `ReactorBackend` implies every other `Reactor*` gate and all five route
//!     gates are declared in `Element/Mountain/Cargo.toml`;
//!   - every source-resolved profile has one generated descriptor and every
//!     generated descriptor has one source-resolved profile;
//!   - each descriptor's `Shell` agrees with the build-branch classification
//!     `Route::Preset::Is_Server_Shell` (`Browser`/`Node` → Rest server path;
//!     `Tauri`/`Electron` → Tauri desktop path, so Tauri profiles are packaged
//!     as Tauri and Electron profiles use the same desktop packaging);
//!   - Tauri capability/permission facts come from the existing
//!     `Tools::TauriSurface::Validation::Repository::Fn` owner and
//!     plugin-declaration facts from the existing
//!     `Validate::Check::Tauri_Config` owner; Tauri shell profiles require both
//!     to hold (the error names every affected Tauri profile);
//!   - duplicate or unresolved overlay declarations in the Route record are
//!     refused (`Route::Parse::Tables` / `Route::Overlay::All_Overlays`).
//! - `MUST` collect every finding across every profile before failing, and name
//!   the profile, preset and reason (mechanism: one `Findings` vector joined
//!   once).
//! - `MUST NOT` duplicate the profile list, feature lists, capability
//!   validation or plugin scanning: profiles and features come from the
//!   generated descriptors and Cargo tables, capability/permission checks from
//!   `Tools::TauriSurface`, plugin checks from `Validate::Check::Tauri_Config`.
//! - `MUST NOT` write; reads the authored tables and manifests only.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.
//! - Does not inspect packaged artefacts; packaging is checked from the
//!   canonical shell classification and the generated descriptor mapping.
//! - Tauri capability/plugin facts are global to the Tauri host, so their
//!   failure lists every Tauri-shell profile rather than repeating the same
//!   error per profile silently.

const Check: &str = "ProfileMatrixCheck";

const Owner: &str = "Element/Maintain/Configuration/Source/Gate/Check/Surface/Profile_Matrix_Check.rs";

const Schema: &str = "land.profile-matrix-check/1";

const Inputs: &[&str] = &[
	"Element/Maintain/Configuration/Source/Gate/Check/Surface/Profile_Matrix_Check.rs",
	"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor",
	"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor.rs",
	"Element/Maintain/Configuration/Source/Build/Resolution/Route",
	"Element/Maintain/Configuration/Source/Build/Resolution/Route.rs",
	"Element/Common/Configuration/Source/Domain/Profile",
	"Element/Common/Configuration/Source/Domain/Profile.rs",
	"Element/Maintain/Configuration/Source/Template",
	"Element/Maintain/Configuration/Source/Template.rs",
	"Element/Maintain/Configuration/Source/Configuration",
	"Element/Maintain/Configuration/Source/Configuration.rs",
	"Element/Maintain/ConfigurationCore/Source",
	"Element/Maintain/ConfigurationCore/Cargo.toml",
	"Element/Maintain/Configuration/Source/Tools/TauriSurface",
	"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",
	"Element/Maintain/ToolsCore/Source/TauriConfig.rs",
	"Element/Maintain/Configuration/Source/Validate/Check/Tauri_Config.rs",
	".config/land/profiles.toml",
	Common::Profile::Layout::Build::GeneratedDirectory::Const,
	".vscode/land-config.json",
	"Cargo.toml",
	"Element/*/Cargo.toml",
	"Element/Mountain/Configuration",
	"Element/Mountain/permissions",
	"Element/Mountain/capabilities",
	"Element/Mountain/*",
	"Element/Mountain/*.svg",
	"Element/Sky/Source",
	"Element/Wind/Source",
	"Element/Rest/Configuration/Source",
	"Element/Common/Configuration/Source",
	"Element/Cocoon/Source",
	"Substrate/Hosted/Source/MIME/FromExtension.rs",
	"Dependency/Tauri/Dependency/Tauri/crates/tauri/Cargo.toml",
	"Dependency/Tauri/Dependency/Tauri/crates/tauri/permissions",
	"Dependency/Tauri/Dependency/PluginsWorkspace/plugins/*/permissions/**",
	"Target/Knowledge.redb#Upstream.TauriConfig",
];

fn Generator() -> String {
	format!("Maintain.Gate.ProfileMatrixCheck@{Schema}")
}

fn Configuration() -> [(&'static str, &'static str); 2] {
	[("check", Check), ("schema", Schema)]
}

/// Complete declared inputs of the profile-matrix check.
pub fn Declared_Inputs() -> &'static [&'static str] { Inputs }

/// Complete semantic input digest of the profile-matrix check.
pub fn Input_Digest(LandRoot: &Path) -> String {
	crate::Gate::Complete_Inputs::Digest(LandRoot, Inputs)
}

/// Probe the cached profile-matrix pass outcome for tests and reports.
pub fn Cache_Probe(
	LandRoot: &Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Probe(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Record a passing profile-matrix outcome for tests and reports.
pub fn Cache_Record(LandRoot: &Path) -> bool {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Record(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Evict a recorded profile-matrix outcome.
pub fn Cache_Invalidate(LandRoot: &Path) -> bool {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Invalidate(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Validate every generated route profile against the build facts it names.
///
/// # Errors
///
/// Returns one joined message listing every unbuildable profile combination,
/// or the read/resolve error when the authored sources cannot be resolved.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Digest = Input_Digest(&LandRoot);

	let Config = Configuration();

	if let Ok(Probe) = crate::Gate::Generation::At::Outcome_Cache::Probe(
		&LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	) {
		if Probe.Is_Hit() {
			return Ok(());
		}
	}

	let Result = Check_Matrix(&LandRoot);

	match &Result {
		Ok(()) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Record(
				&LandRoot,
				Check,
				"outcome",
				&Digest,
				Owner,
				&Generator(),
				&Config,
			);
		},

		Err(_) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Invalidate(
				&LandRoot,
				Check,
				"outcome",
				&Digest,
				Owner,
				&Generator(),
				&Config,
			);
		},
	}

	Result
}

fn Check_Matrix(LandRoot: &Path) -> Result<(), String> {
	let Pairings = crate::Template::Profiles::Source::Fn(LandRoot)?;

	let Config =
		crate::Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())
			.map_err(|Each| format!("Land configuration: {Each}"))?;

	let Profiles =
		crate::Template::Profiles::Resolve::All(LandRoot, &Config, &Pairings)
			.map_err(|Each| format!("route profiles: {Each}"))?;

	let Descriptors = crate::Build::Resolution::Profile_Descriptor::All();

	let Mountain_Features =
		Features_Of(&LandRoot.join("Element/Mountain/Cargo.toml"))?;

	let Rest_Features = Features_Of(&LandRoot.join("Element/Rest/Cargo.toml"))?;

	let Rest_Names: BBTreeSet<String> = Rest_Features.keys().cloned().collect();

	let mut Findings: Vec<String> = Vec::new();

	// ---- 1. The single pure invariant module over the canonical table -----

	Findings.extend(
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_All(
			Descriptors,
		),
	);

	Findings.extend(
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_All_Declared(
			Descriptors,

			&{ let Eliminated: BBTreeSet<String> = Mountain_Features.keys().cloned().collect(); Eliminated },

			&Rest_Names,
		),
	);

	Findings.extend(
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_Mountain_Features(
			&Mountain_Features,
		),
	);

	// ---- 2. Resolved source profiles and generated descriptors agree -----

	let Resolved_Names: BBTreeSet<&str> =
		Profiles.iter().map(|Each| Each.Name.as_str()).collect();

	let Descriptor_Names: BBTreeSet<&str> =
		Descriptors.iter().map(|Each| Each.Name).collect();

	for Name in &Resolved_Names {
		if !Descriptor_Names.contains(*Name) {
			Findings.push(format!(
				"profile {Name}: resolved from the route sources but absent \
				 from generated Profile_Descriptors.rs; regenerate the \
				 profile matrix"
			));
		}
	}

	for Name in &Descriptor_Names {
		if !Resolved_Names.contains(*Name) {
			Findings.push(format!(
				"profile {Name}: generated descriptor has no resolved source \
				 profile; regenerate the profile matrix"
			));
		}
	}

	// ---- 3. Descriptor shell agrees with the build branch classification --

	for Descriptor in Descriptors {
		let Server_Shell =
			crate::Build::Resolution::Route::Preset::Is_Server_Shell::Fn(
				LandRoot,
				&Descriptor.Preset,
			)
			.map_err(|Each| Each.to_string())?;

		if Server_Shell != matches!(Descriptor.Shell, "Browser" | "Node") {
			Findings.push(format!(
				"profile {} (preset {}): descriptor Shell `{}` disagrees \
				 with the build branch Is_Server_Shell={Server_Shell}; \
				 Tauri/Electron profiles must be packaged through the Tauri \
				 desktop path and Browser/Node profiles through the Rest \
				 server path",
				Descriptor.Name, Descriptor.Preset, Descriptor.Shell
			));
		}
	}

	// ---- 4. Tauri capability/plugin facts from their existing owners ------

	let Surface =
		crate::Tools::TauriSurface::Validation::Repository::Fn(LandRoot);

	let Options = ::ValidateModel::Options::ValidateModelOptionsRow {
		Root: Some(LandRoot.to_path_buf()),

		..Default::default()
	};

	// Reuse the shared validator report cache for the `tauri-config` sub-check
	// so a cold profile-matrix run does not re-scan the Tauri tree twice.
	let Session = crate::Validate::Incremental::Session::New(LandRoot);

	let Tauri_Config = match crate::Validate::Registry::Find("tauri-config") {
		Some(Checker) => {
			crate::Validate::Incremental::Run_Validator(
				&Session, &Checker, &Options,
			)
		},

		None => crate::Validate::Check::Tauri_Config::Run(&Options),
	};

	let Plugin_Errors: Vec<String> = Tauri_Config
		.Results
		.iter()
		.filter(|Each| {
			Each.Level == ::ValidateModel::Report::Level::Error
				&& Each.Check.to_lowercase().contains("plugin")
		})
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	Findings.extend(
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_All_Host_Facts(
			Descriptors,

			&crate::Build::Resolution::Profile_Descriptor::Invariants::Host_Facts {
			Capability_Errors: { let Eliminated: Vec<String> = Surface
		.Errors
		.iter()
		.filter(|Error| {
			Error.starts_with(
				crate::Tools::TauriSurface::Constant::Artifact::CapabilitiesDirectory::Const,
			)

				|| Error.starts_with(
					crate::Tools::TauriSurface::Constant::Artifact::Permissions::Const,
				)

				|| Error.starts_with(
					crate::Tools::TauriSurface::Constant::Artifact::ProfilePermissionsDirectory::Const,
				)
		})
		.cloned()
		.collect(); Eliminated },

			Plugin_Errors,
		},
		),
	);

	// ---- 5. Contradictory overlay declarations ----------------------------

	Findings.extend(Check_Overlays(LandRoot)?);

	match Findings.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"{} unbuildable route-profile combination(s): {}",
				Findings.len(),
				Findings.join(" | ")
			))
		},
	}
}

/// Refuse duplicate overlay declarations, overlays naming a missing preset,
/// and overlay rows whose implied preset/row disagree.
fn Check_Overlays(LandRoot: &Path) -> Result<Vec<String>, String> {
	let Tables = crate::Build::Resolution::Route::Parse::Tables::Fn(LandRoot)
		.map_err(|Each| Each.to_string())?;

	let mut Findings: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Overlay in &Tables.Overlays {
		if !Seen.insert(Overlay.Name.clone()) {
			Findings.push(format!(
				"overlay {}: duplicate overlay declaration in the Route record",
				Overlay.Name
			));
		}

		if let Some(Preset) = &Overlay.Preset {
			if !Tables.Presets.iter().any(|Each| Each.Name == *Preset) {
				Findings.push(format!(
					"overlay {}: names preset `{Preset}` missing from the \
					 Route record",
					Overlay.Name
				));
			}
		}
	}

	let Rows =
		crate::Build::Resolution::Route::Overlay::All_Overlays::Fn(LandRoot)
			.map_err(|Each| Each.to_string())?;

	for Row in &Rows {
		match (&Row.Preset, &Row.Row) {
			(Some(Preset), Some(Route_Row)) => {
				if Route_Row.Preset != *Preset {
					Findings.push(format!(
						"overlay {}: implied route row preset `{}` disagrees \
						 with overlay preset `{Preset}`",
						Row.Overlay, Route_Row.Preset
					));
				}
			},

			(None, None) => {},

			_ => {
				Findings.push(format!(
					"overlay {}: implied preset and route row disagree (one \
					 is absent)",
					Row.Overlay
				));
			},
		}
	}

	Ok(Findings)
}

/// Read the `[features]` table of a Cargo manifest as feature -> implied items.
fn Features_Of(At: &Path) -> Result<BBTreeMap<String, Vec<String>>, String> {
	let Text = Hosted::Scan::File::Text(At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Value: toml::Value = toml::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Table = Value
		.get("features")
		.and_then(toml::Value::as_table)
		.ok_or_else(|| format!("{}: missing [features] table", At.display()))?;

	Ok(Table
		.iter()
		.map(|(Name, Value)| {
			(
				Name.clone(),
				Value
					.as_array()
					.map(|Each| {
						Each.iter()
							.filter_map(toml::Value::as_str)
							.map(str::to_string)
							.collect()
					})
					.unwrap_or_default(),
			)
		})
		.collect())
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
