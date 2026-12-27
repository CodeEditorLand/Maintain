//! # Gate::Check::Surface::Profile_Matrix_Check: every generated route profile resolves to a buildable combination
//!
//! ## Contract
//!
//! - `Fn`: resolve every route profile (base and `-reactor` variation) from the
//!   authored sources through `Template::Profiles::Source` /
//!   `Template::Profiles::Resolve::All` — the same derivation the profile
//!   generator and the build resolver read — and refuse combinations no build
//!   can honour:
//!   - a feature named by a generated profile is not declared in
//!     `Element/Mountain/Cargo.toml` (`[features]`), which every generated
//!     Cargo alias targets;
//!   - `ReactorBackend` does not imply every other `Reactor*` gate, or one of
//!     the five `Route*` gates is not declared;
//!   - a published `IconVariant` key does not parse through
//!     `Icon::Variant::Enum::From_Key`, or its authored SVG art is missing from
//!     `Element/Mountain`;
//!   - a Rest-kind (`Browser`/`Node` preset shell) `-reactor` variation: the
//!     Rest server path runs the prebuilt server and never forwards
//!     `CargoFeatures`, while Rest's only Reactor gate is `RestReactorBuild`,
//!     which no profile selects — so the published `ReactorBackend` compiles
//!     nothing;
//!   - an Electron-shell preset: it is not a Tauri window host, yet the build
//!     resolver sends it down the Tauri `pnpm tauri build` path while the
//!     matrix packages the Rest tree, so the Tauri artefact is discarded.
//! - `MUST` collect every finding across every profile before failing, and name
//!   the profile, preset, offending key and the file that owns the fact
//!   (mechanism: one `Findings` vector joined once).
//! - `MUST NOT` duplicate the profile list or the preset shells: profiles come
//!   from `Resolve::All`, server shells from `Preset::Is_Server_Shell`, icon
//!   art paths from `Icon::Variant::Enum::Source_File`.
//! - `MUST NOT` write; reads the authored tables only.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.
//! - Does not inspect packaged artefacts or the `.notes` build matrix script;
//!   the Electron/Rest packaging mismatch is reported from the Maintain-side
//!   facts (preset shell, build branch, feature declaration).

/// Validate every generated route profile against the build facts it names.
///
/// # Errors
///
/// Returns one joined message listing every unbuildable profile combination,
/// or the read/resolve error when the authored sources cannot be resolved.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Pairings = crate::Template::Profiles::Source::Fn(&LandRoot)?;

	let Config =
		crate::Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())
			.map_err(|Each| format!("Land configuration: {Each}"))?;

	let Profiles =
		crate::Template::Profiles::Resolve::All(&LandRoot, &Config, &Pairings)
			.map_err(|Each| format!("route profiles: {Each}"))?;

	let Mountain_Features =
		Features_Of(&LandRoot.join("Element/Mountain/Cargo.toml"))?;

	let Rest_Features = Features_Of(&LandRoot.join("Element/Rest/Cargo.toml"))?;

	let mut Findings:Vec<String> = Vec::new();

	// The umbrella must imply every other Reactor gate: a -reactor profile
	// enables only `ReactorBackend`, so a gate missing from its list would be
	// compiled out of every variation without any error.
	match Mountain_Features.get("ReactorBackend") {
		Some(Umbrella) => {
			for Name in Mountain_Features.keys() {
				if Name.starts_with("Reactor")
					&& Name != "ReactorBackend"
					&& !Umbrella.contains(Name)
				{
					Findings.push(format!(
						"Mountain Cargo.toml: `ReactorBackend` does not imply \
						 `{Name}`; every -reactor profile would compile without it"
					));
				}
			}
		},

		None => {
			Findings.push(String::from(
				"Mountain Cargo.toml: missing `ReactorBackend` feature",
			))
		},
	}

	for Feature in [
		"RouteServer",
		"RouteWindow",
		"RouteEmbedded",
		"RouteIPC",
		"RouteCocoon",
	] {
		if !Mountain_Features.contains_key(Feature) {
			Findings.push(format!(
				"Mountain Cargo.toml: route gate `{Feature}` is not a declared \
				 feature"
			));
		}
	}

	// Both authored SVG art sources back `Icon::Variant::Enum::Source_File`.
	for Art in ["app-icon.svg", "app-icon-reactor.svg"] {
		if !LandRoot.join("Element/Mountain").join(Art).is_file() {
			Findings.push(format!(
				"Element/Mountain/{Art}: authored icon art is missing"
			));
		}
	}

	if !LandRoot.join("Element/Mountain/tauri.conf.json").is_file() {
		Findings.push(String::from(
			"Element/Mountain/tauri.conf.json: the tracked Tauri base config \
			 is missing",
		));
	}

	let Rest_Gate = Rest_Features.contains_key("RestReactorBuild");

	for Profile in &Profiles {
		let Server_Shell =
			crate::Build::Resolution::Route::Preset::Is_Server_Shell::Fn(
				&LandRoot,
				&Profile.Preset,
			)
			.map_err(|Each| Each.to_string())?;

		let Preset = crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
			&LandRoot,
			&Profile.Preset,
		)
		.map_err(|Each| Each.to_string())?;

		let Shell =
			Preset.as_ref().map(|Each| Each.Shell.as_str()).unwrap_or("");

		let Reactor = Profile.Name.ends_with(
			crate::Build::Resolution::Route::Output::Features::Reactor_Suffix,
		);

		// Every generated Cargo alias targets `-p Mountain`, so every feature
		// the profile publishes must exist in Mountain's feature table.
		for Feature in &Profile.Features {
			if !Mountain_Features.contains_key(Feature) {
				Findings.push(format!(
					"profile {} (preset {}): feature `{Feature}` is not declared \
					 in Element/Mountain/Cargo.toml; the generated alias and \
					 pairings would fail to compile",
					Profile.Name, Profile.Preset
				));
			}
		}

		// A published icon identity must parse and have its authored art.
		if let Some(Key) = Profile.Environment.get("IconVariant") {
			match crate::Icon::Variant::Enum::From_Key(Key) {
				Some(Variant) => {
					let Art = Variant.Source_File();

					if !LandRoot.join("Element/Mountain").join(Art).is_file() {
						Findings.push(format!(
							"profile {}: icon variant `{Key}` has no authored \
							 art at Element/Mountain/{Art}",
							Profile.Name
						));
					}
				},

				None => {
					Findings.push(format!(
						"profile {}: IconVariant `{Key}` is not a known icon \
						 variant (Element/Maintain Icon::Variant::Enum::From_Key)",
						Profile.Name
					));
				},
			}
		}

		if Server_Shell && Reactor {
			Findings.push(format!(
				"profile {} (preset {}, shell {Shell}): Rest-kind Reactor \
				 variation runs the prebuilt Rest server, which never forwards \
				 `CargoFeatures`, so the published `ReactorBackend` compiles \
				 nothing; Rest's Reactor lane is `RestReactorBuild` ({}). Map \
				 this variation to `RestReactorBuild` and build Rest with it, \
				 or drop the variation",
				Profile.Name,
				Profile.Preset,
				match Rest_Gate {
					true => {
						"declared in Element/Rest/Cargo.toml but selected by no \
						 profile"
					},

					false => "not declared in Element/Rest/Cargo.toml",
				}
			));
		}

		if Shell == "Electron" {
			Findings.push(format!(
				"profile {} (preset {}): Electron-shell preset is not a Tauri \
				 window host, yet the build resolver sends it down the Tauri \
				 `pnpm tauri build` path while the matrix packages the Rest \
				 tree, so the Tauri artefact is discarded. Declare the \
				 Electron build command/artefact, or route Electron presets \
				 through the Rest server branch",
				Profile.Name, Profile.Preset
			));
		}
	}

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

/// Read the `[features]` table of a Cargo manifest as feature -> implied items.
fn Features_Of(At:&Path) -> Result<BTreeMap<String, Vec<String>>, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Value:toml::Value = toml::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Table = Value
		.get("features")
		.and_then(toml::Value::as_table)
		.ok_or_else(|| format!("{}: missing [features] table", At.display()))?;

	Ok(Table
		.iter()
		.map(|(Name, Value)| {
			let Items = Value
				.as_array()
				.map(|Each| {
					Each.iter()
						.filter_map(toml::Value::as_str)
						.map(str::to_string)
						.collect()
				})
				.unwrap_or_default();

			(Name.clone(), Items)
		})
		.collect())
}

use std::{collections::BTreeMap, path::Path};
