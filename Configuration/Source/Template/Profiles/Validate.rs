//! # Template::Profiles::Validate: validate the generated profile matrix against the source tables

/// The authored route-preset table exposes exactly these named presets,
/// derived from the one Common owner (`Common::Domain::Route::Presets::Const::Const`)
/// so the count is never mirrored here.
pub const Expected_Preset_Count: usize =
	Common::Domain::Route::Presets::Const::Const.len();

/// Validate the preset rows: exactly `Expected_Preset_Count` rows with
/// non-empty unique names.
///
/// The route-preset table is owned by `Common::Domain::Route::Presets::Const::Const`
/// and projected by `Build::Resolution::Route::Parse::Tables`; this predicate
/// is the pure check the source-table validator and its negative controls use.
///
/// # Errors
///
/// Returns a message naming the preset count or the offending preset row.
pub fn Validate_Preset_Rows(
	Presets: &[crate::Build::Resolution::Route::Table::Preset::TablePreset],
) -> Result<(), String> {
	if Presets.len() != Expected_Preset_Count {
		return Err(format!(
			"profile matrix: Presets.rs exposes {} named route presets; expected {Expected_Preset_Count}",
			Presets.len()
		));
	}

	let mut Seen_Presets: BBTreeSet<&str> = BBTreeSet::new();

	for Preset in Presets {
		if Preset.Name.is_empty() || !Seen_Presets.insert(Preset.Name.as_str())
		{
			return Err(format!(
				"profile matrix: route preset `{}` is empty or declared more than once in Presets.rs",
				Preset.Name
			));
		}
	}

	Ok(())
}

/// Validate the authored source tables the generated profile matrix derives
/// from: the named route presets, the stable icon variant keys and the
/// authored icon art files.
///
/// This is the one owner of the preset/icon checks that used to live in the
/// removed `profiles` validator: the template generator, `Maintain Template`,
/// `Maintain Template --Check` and `CodegenCheck` call `Validate::Fn`, which
/// runs these predicates; the pure `Profile_Descriptor::Invariants` predicates
/// remain the buildability owner.
///
/// # Errors
///
/// Returns a message naming the disagreeing source table, preset, icon key or
/// missing authored icon art file.
pub fn Validate_Source_Tables(LandRoot: &Path) -> Result<(), String> {
	let Tables = crate::Build::Resolution::Route::Parse::Tables::Fn(LandRoot)
		.map_err(|Cause| {
		format!("profile matrix: route tables: {Cause}")
	})?;

	Validate_Preset_Rows(&Tables.Presets)?;

	let mut Seen_Icons: BBTreeSet<&str> = BBTreeSet::new();

	for Variant in ::Icon::Variant::IconVariant::All {
		let Key = Variant.Key();

		if !Seen_Icons.insert(Key)
			|| ::Icon::Variant::IconVariant::From_Key(Key) != Some(*Variant)
		{
			return Err(format!(
				"profile matrix: icon variant key `{Key}` is not a unique stable Icon/Variant.rs key"
			));
		}

		let Art = LandRoot.join("Element/Mountain").join(Variant.Source_File());

		if !Art.is_file() {
			return Err(format!(
				"profile matrix: authored icon art {} is missing",
				Art.display()
			));
		}
	}

	Ok(())
}

/// Validate one resolved profile's Cargo profile declaration and the
/// `NODE_ENV` it publishes: the profile must name a root Cargo `[profile.*]`
/// key, and release builds publish `production` while every other build
/// publishes `development` (the build/export stages fall back to `NODE_ENV`
/// when a stage runs without the generated descriptor).
///
/// # Errors
///
/// Returns a message naming the profile, Cargo profile or `NODE_ENV`
/// disagreement.
pub fn Validate_Cargo_Profile(
	Name: &str,

	Cargo_Profile: &str,

	Node_Env: Option<&str>,

	Cargo_Profiles: &BBTreeSet<String>,
) -> Result<(), String> {
	if !Cargo_Profiles.contains(Cargo_Profile) {
		return Err(format!(
			"profile matrix: `{Name}` cargo profile `{Cargo_Profile}` is not declared in root Cargo.toml [profile.*]"
		));
	}

	let Expected_Node_Env = match Cargo_Profile {
		"release" => "production",

		_ => "development",
	};

	match Node_Env {
		Some(Actual) if Actual == Expected_Node_Env => Ok(()),

		Actual => {
			Err(format!(
				"profile matrix: `{Name}` env NODE_ENV `{}` disagrees with Cargo profile `{Cargo_Profile}` (expected `{Expected_Node_Env}`)",
				Actual.unwrap_or("undefined")
			))
		},
	}
}

/// Validate every resolved profile and its generated descriptor against the
/// Route record, preset table, feature composer and icon resolver.
///
/// Returns the non-fatal matrix warnings on success. An impossible combination
/// or a value that disagrees with its source table is refused before any
/// generated artefact is written.
///
/// # Errors
///
/// Returns the first validation refusal as a message.
pub fn Fn(
	LandRoot: &Path,

	Config: &Configuration::MaintainConfigurationRow,

	Profiles: &[Resolved],
) -> Result<Vec<String>, String> {
	if Profiles.is_empty() {
		return Err(String::from(
			"profile matrix: no generated route profiles resolved",
		));
	}

	Validate_Source_Tables(LandRoot)?;

	// The compiled generated table is checked by the same pure invariants the
	// gate and the generated compile-time assertions use, so source validation
	// and the buildability gate cannot disagree about the committed matrix.
	let Intrinsic =
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_All(
			crate::Build::Resolution::Profile_Descriptor::All(),
		);

	if !Intrinsic.is_empty() {
		return Err(format!(
			"profile matrix: generated descriptor invariants failed: {}",
			Intrinsic.join("; ")
		));
	}

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	let mut Warnings: Vec<String> = Vec::new();

	let Cargo_Manifest = Hosted::Scan::File::Text(&LandRoot.join("Cargo.toml"))
		.map_err(|Cause| format!("profile matrix: root Cargo.toml: {Cause}"))?;

	let Cargo_Value: toml::Value = toml::from_str(&Cargo_Manifest)
		.map_err(|Cause| format!("profile matrix: root Cargo.toml: {Cause}"))?;

	let Cargo_Profiles: BBTreeSet<String> = Cargo_Value
		.get("profile")
		.and_then(toml::Value::as_table)
		.map(|Table| Table.keys().cloned().collect())
		.unwrap_or_default();

	for Profile in Profiles {
		let Name = Profile.Name.as_str();

		if !Seen.insert(Name.to_string()) {
			return Err(format!(
				"profile matrix: duplicate generated profile `{Name}`"
			));
		}

		if Profile.Reactor != Name.ends_with(Route_Features::Reactor_Suffix) {
			return Err(format!(
				"profile matrix: `{Name}` reactor={} disagrees with its suffix",
				Profile.Reactor
			));
		}

		let Expected_Base =
			Name.strip_suffix(Route_Features::Reactor_Suffix).unwrap_or(Name);

		if Profile.Base != Expected_Base {
			return Err(format!(
				"profile matrix: `{Name}` base `{}` disagrees with `{Expected_Base}`",
				Profile.Base
			));
		}

		Validate_Cargo_Profile(
			Name,
			&Profile.Cargo_Profile,
			Profile
				.Environment
				.get(Hosted::Environment::Typed::NODE_ENV)
				.map(String::as_str),
			&Cargo_Profiles,
		)?;

		let Row = Route_Profile::Fn(LandRoot, &Profile.Base)
			.map_err(|Cause| format!("profile {Name}: route table: {Cause}"))?
			.ok_or_else(|| {
				format!(
					"profile {Name}: no Route record row for base `{}`",
					Profile.Base
				)
			})?;

		Compare(Name, "Preset", &Profile.Preset, &Row.Preset)?;

		Compare(
			Name,
			Common::Domain::Route::Environment::Route,
			&Profile.LandRoute,
			&Row.LandRoute,
		)?;

		Compare(Name, "Variant", &Profile.Variant, &Row.Variant)?;

		Compare(Name, "Pack", &Profile.Pack, &Row.Pack)?;

		Compare(Name, "Product", &Profile.Product, &Row.Rest)?;

		if Profile.Boot != Row.Boot {
			return Err(format!(
				"profile matrix: `{Name}` Boot={} disagrees with the Route row ({})",
				Profile.Boot, Row.Boot
			));
		}

		let Preset = Preset_Row::Fn(LandRoot, &Row.Preset)
			.map_err(|Cause| format!("profile {Name}: preset: {Cause}"))?
			.ok_or_else(|| {
				format!(
					"profile matrix: `{Name}` names preset `{}` missing from the Route record",
					Row.Preset
				)
			})?;

		Compare(Name, "Shell", &Profile.Shell, &Preset.Shell)?;

		Compare(Name, "Workbench", &Profile.Workbench, &Preset.Workbench)?;

		Compare(
			Name,
			"ExtensionHost",
			&Profile.ExtensionHost,
			&Preset.ExtensionHost,
		)?;

		Compare(Name, "Transport", &Profile.Transport, &Preset.Transport)?;

		Compare(
			Name,
			"Preset_Compile",
			&Profile.Preset_Compile,
			&Preset.Compile,
		)?;

		let Expected_Route =
			Route_Features::Fn(LandRoot, Some(Row.Preset.as_str())).map_err(
				|Cause| format!("profile {Name}: route features: {Cause}"),
			)?;

		if Profile.Route_Features != Expected_Route {
			return Err(format!(
				"profile matrix: `{Name}` Route_Features {:?} disagree with preset `{}` ({:?})",
				Profile.Route_Features, Row.Preset, Expected_Route
			));
		}

		if Profile.DevLog != Route_Features::DevLog(&Profile.Base) {
			return Err(format!(
				"profile matrix: `{Name}` DevLog={} disagrees with the profile kind",
				Profile.DevLog
			));
		}

		let Expected_Features = Cargo_Features::Fn(
			LandRoot,
			&Profile.Base,
			Some(Row.Preset.as_str()),
			Profile.Reactor,
			None,
		)
		.map_err(|Cause| format!("profile {Name}: features: {Cause}"))?;

		if Profile.Features != Expected_Features {
			return Err(format!(
				"profile matrix: `{Name}` Features {:?} disagree with the shared composer ({:?})",
				Profile.Features, Expected_Features
			));
		}

		let mut Unique: BBTreeSet<&str> = BBTreeSet::new();

		for Feature in &Profile.Features {
			if !Unique.insert(Feature.as_str()) {
				return Err(format!(
					"profile matrix: `{Name}` repeats Cargo feature `{Feature}`"
				));
			}
		}

		if Profile.Features.first().map(String::as_str)
			!= Some(Route_Features::Core_Feature)
		{
			return Err(format!(
				"profile matrix: `{Name}` Features must start with the unified core `{}` (found {:?})",
				Route_Features::Core_Feature,
				Profile.Features
			));
		}

		let Has_Umbrella =
			Profile.Features.iter().any(|Each| Each == "ReactorBackend");

		if Profile.Reactor != Has_Umbrella {
			return Err(format!(
				"profile matrix: `{Name}` reactor={} but ReactorBackend present={Has_Umbrella}",
				Profile.Reactor
			));
		}

		let Expected_Icon =
			::Icon::Variant::IconVariant::Of_Environment(&Profile.Environment)
				.Key();

		Compare(Name, "Icon", &Profile.Icon, Expected_Icon)?;

		if Profile.Reactor != (Profile.Icon == "reactor") {
			return Err(format!(
				"profile matrix: `{Name}` reactor={} but icon `{}`",
				Profile.Reactor, Profile.Icon
			));
		}

		if let Some(Env_Features) = Profile.Environment.get("CargoFeatures") {
			let Expected = Profile.Features.join(",");

			if Env_Features != &Expected {
				return Err(format!(
					"profile matrix: `{Name}` environment CargoFeatures `{Env_Features}` disagree with the descriptor `{Expected}`"
				));
			}
		}

		if let Some(Env_Icon) = Profile.Environment.get("IconVariant") {
			if Env_Icon != &Profile.Icon {
				return Err(format!(
					"profile matrix: `{Name}` environment IconVariant `{Env_Icon}` disagrees with descriptor icon `{}`",
					Profile.Icon
				));
			}
		}

		let Rest_Kind =
			crate::Build::Resolution::Route::Output::Features::Is_Rest_Shell(
				&Profile.Shell,
			);

		let Rest_Gate = crate::Build::Resolution::Route::Output::Features::Rest_Reactor_Gate;

		let Has_Rest_Gate =
			Profile.Features.iter().any(|Feature| Feature == Rest_Gate);

		if Rest_Kind && Profile.Reactor && !Has_Rest_Gate {
			return Err(format!(
				"profile matrix: Rest-kind `-reactor` profile `{Name}` does not select `{Rest_Gate}`; the Rest server would compile without its Reactor build path"
			));
		}

		if Has_Rest_Gate && !(Rest_Kind && Profile.Reactor) {
			return Err(format!(
				"profile matrix: `{Name}` selects Rest-only `{Rest_Gate}` but is not a Rest-kind `-reactor` profile"
			));
		}

		// Air is a separate sidecar binary: its selected Cargo features travel
		// in the profile environment and must agree with the same pure
		// projection the build driver uses.
		let Expected_Air =
			crate::Build::Resolution::Route::Output::Cargo_Features::Air_Features(
				Profile.Reactor, Rest_Kind, None,
			);

		let Expected_Air_Joined = Expected_Air.join(",");

		let Actual_Air = Profile
			.Environment
			.get("AirFeatures")
			.map(String::as_str)
			.unwrap_or("");

		if Actual_Air != Expected_Air_Joined.as_str() {
			return Err(format!(
				"profile matrix: `{Name}` environment AirFeatures `{Actual_Air}` disagrees with the shared Air composer `{Expected_Air_Joined}`"
			));
		}

		if !Expected_Air.is_empty()
			&& Profile
				.Environment
				.get("LAND_REACTOR_INDEXING")
				.map(String::as_str)
				!= Some("1")
		{
			return Err(format!(
				"profile matrix: `{Name}` selects Air features but does not publish LAND_REACTOR_INDEXING=1"
			));
		}

		if Profile.Shell == "Electron" {
			let Command =
				crate::Configuration::Profile::CLI::Inspect::Command::Fn(
					Name, Config,
				);

			if !Command.contains("tauri") {
				return Err(format!(
					"profile matrix: Electron-compat shell profile `{Name}` (legacy label; Tauri-built) resolves `{Command}`, not the Tauri build command its packaging expects"
				));
			}
		}
	}

	for Profile in Profiles {
		if !Profile.Reactor
			&& !Seen.contains(&format!(
				"{}{}",
				Profile.Name,
				Route_Features::Reactor_Suffix
			)) {
			return Err(format!(
				"profile matrix: base `{}` has no generated `-reactor` variation",
				Profile.Name
			));
		}
	}

	if Profiles.iter().any(|Each| {
		Each.Cargo_Profile == "release" || Each.Base.starts_with("release")
	}) && LandRoot.join("Element/Mountain/tauri.conf.prod.json").is_file()
	{
		Warnings.push(String::from(
			"release profiles use tracked tauri.conf.json plus the per-host --config override; Element/Mountain/tauri.conf.prod.json is not selected",
		));
	}

	Ok(Warnings)
}

/// Compare one descriptor string field with its source-table value.
fn Compare(
	Name: &str,

	Field: &str,

	Actual: &str,

	Expected: &str,
) -> Result<(), String> {
	if Actual == Expected {
		return Ok(());
	}

	Err(format!(
		"profile matrix: `{Name}` {Field} `{Actual}` disagrees with source table `{Expected}`"
	))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::{
	Build::Resolution::Route::{
		Output::{Cargo_Features, Features as Route_Features},
		Preset::Preset_Row,
		Profile::For_Profile as Route_Profile,
	},
	Configuration,
	Template::Profiles::Resolve::Resolved,
};
