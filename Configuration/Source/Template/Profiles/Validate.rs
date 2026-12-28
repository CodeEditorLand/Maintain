//! # Template::Profiles::Validate: validate the generated profile matrix against the source tables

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
	LandRoot:&Path,

	Config:&Configuration::Struct,

	Profiles:&[Resolved],
) -> Result<Vec<String>, String> {

	if Profiles.is_empty() {
		return Err(String::from(
			"profile matrix: no generated route profiles resolved",
		));
	}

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

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	let mut Warnings:Vec<String> = Vec::new();

	for Profile in Profiles {
		let Name = Profile.Name.as_str();

		if !Seen.insert(Name.to_string()) {
			return Err(format!(
				"profile matrix: duplicate generated profile `{Name}`"
			));
		}

		let Expected_Reactor = Name.ends_with(Route_Features::Reactor_Suffix);

		if Profile.Reactor != Expected_Reactor {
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

		let Row = Route_Profile::Fn(LandRoot, &Profile.Base)
			.map_err(|Cause| format!("profile {Name}: route table: {Cause}"))?
			.ok_or_else(|| {
				format!(
					"profile {Name}: no Route record row for base `{}`",

					Profile.Base
				)
			})?;

		Compare(Name, "Preset", &Profile.Preset, &Row.Preset)?;

		Compare(Name, "LandRoute", &Profile.LandRoute, &Row.LandRoute)?;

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

		let Expected_DevLog = Route_Features::DevLog(&Profile.Base);

		if Profile.DevLog != Expected_DevLog {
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

		let mut Unique:BTreeSet<&str> = BTreeSet::new();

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
			crate::Icon::Variant::Enum::Of_Environment(&Profile.Environment)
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
	Name:&str,

	Field:&str,

	Actual:&str,

	Expected:&str,
) -> Result<(), String> {

	if Actual == Expected {
		return Ok(());
	}

	Err(format!(
		"profile matrix: `{Name}` {Field} `{Actual}` disagrees with source table `{Expected}`"
	))
}

use std::{collections::BTreeSet, path::Path};

use crate::{
	Build::Resolution::Route::{
		Output::{Cargo_Features, Features as Route_Features},
		Preset::Preset_Row,
		Profile::For_Profile as Route_Profile,
	},
	Configuration,
	Template::Profiles::Resolve::Resolved,
};
