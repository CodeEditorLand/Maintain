//! # Template::Profiles::Project: write the generated profile configs and pairings

/// Project the generated profile configs, pairing manifest and alias table.
///
/// # Errors
///
/// Returns an error when the authored source, route table or configuration
/// cannot be read, a profile cannot be resolved or rendered, or a generated
/// file cannot be written or removed.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {
	let Pairings = Source::Fn(LandRoot)?;

	let Config =
		Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())
			.map_err(|Cause| format!("Land configuration: {Cause}"))?;

	let Resolved = Resolve::All(LandRoot, &Config, &Pairings)?;

	let Profiles_Dir = LandRoot.join(".config/land/generated/profiles");

	let Pairings_Path = LandRoot.join(".config/land/generated/pairings.toml");

	let Aliases_Path = LandRoot.join(".config/land/generated/aliases.toml");

	let mut Outputs:Vec<(PathBuf, String)> = Vec::new();

	for Profile in &Resolved {
		Outputs.push((
			Profiles_Dir.join(format!("{}.toml", Profile.Name)),
			Render::Profile::Fn(Profile)?,
		));
	}

	Outputs.push((Pairings_Path, Render::Pairings::Fn(&Resolved)?));

	Outputs.push((Aliases_Path, Render::Aliases::Fn(&Resolved)?));

	let Expected:BTreeSet<String> =
		Resolved.iter().map(|Each| format!("{}.toml", Each.Name)).collect();

	let mut Stale:Vec<PathBuf> = Vec::new();

	if let Ok(Entries) = std::fs::read_dir(&Profiles_Dir) {
		for Entry in Entries.flatten() {
			let Name = Entry.file_name().to_string_lossy().to_string();

			if Name.ends_with(".toml") && !Expected.contains(&Name) {
				Stale.push(Entry.path());
			}
		}
	}

	let mut Changed = !Stale.is_empty();

	for (Path, Text) in &Outputs {
		let Existing = std::fs::read_to_string(Path).ok();

		if Existing.as_deref() != Some(Text.as_str()) {
			Changed = true;
		}
	}

	if DryRun {
		return Ok(Changed);
	}

	std::fs::create_dir_all(&Profiles_Dir)
		.map_err(|Cause| format!("{}: {Cause}", Profiles_Dir.display()))?;

	for Path in Stale {
		std::fs::remove_file(&Path)
			.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;
	}

	for (Path, Text) in &Outputs {
		let Existing = std::fs::read_to_string(Path).ok();

		if Existing.as_deref() == Some(Text.as_str()) {
			continue;
		}

		std::fs::write(Path, Text)
			.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;
	}

	Ok(Changed)
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use crate::{
	Configuration,
	Template::Profiles::{Render, Resolve, Source},
};

#[cfg(test)]
mod Tests {
	use super::*;

	fn Land_Root() -> PathBuf {
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
	}

	#[test]
	fn Every_Route_Profile_Resolves() {
		let Root = Land_Root();

		let Pairings = Source::Fn(&Root).expect("pairing source parses");

		let Config =
			Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
				.expect("land configuration parses");

		let Profiles = Resolve::All(&Root, &Config, &Pairings)
			.expect("every route profile resolves");

		assert_eq!(
			Profiles.len(),
			96,
			"48 base route profiles plus 48 -reactor variations"
		);

		assert_eq!(
			Profiles
				.iter()
				.filter(|Each| Each.Name.ends_with("-reactor"))
				.count(),
			48,
			"every base profile has a Reactor variation"
		);

		for Profile in &Profiles {
			for Key in [
				"LandPreset",
				"LandRoute",
				"Variant",
				"Pack",
				"Boot",
				"Product",
				"ProductFlavor",
				"TierIPC",
			] {
				assert!(
					Profile.Environment.contains_key(Key),
					"{} env carries {Key}",
					Profile.Name
				);
			}

			if Profile.Name.ends_with("-reactor") {
				assert_eq!(
					Profile.Features.first().map(String::as_str),
					Some("ReactorBackend"),
					"{} prepends ReactorBackend",
					Profile.Name
				);

				assert!(
					Profile
						.Environment
						.get("CargoFeatures")
						.is_some_and(|Each| Each.starts_with("ReactorBackend")),
					"{} env publishes Reactor CargoFeatures",
					Profile.Name
				);

				assert_eq!(
					Profile.Environment.get("IconVariant").map(String::as_str),
					Some("reactor"),
					"{} env selects the Reactor icon",
					Profile.Name
				);

				let Base = Profile.Name.trim_end_matches("-reactor");

				assert!(
					Profiles.iter().any(|Each| Each.Name == Base),
					"{Base} base profile exists beside {}",
					Profile.Name
				);
			} else {
				assert!(
					!Profile
						.Features
						.iter()
						.any(|Each| Each == "ReactorBackend"),
					"{} base profile stays non-Reactor",
					Profile.Name
				);

				assert_ne!(
					Profile.Environment.get("IconVariant").map(String::as_str),
					Some("reactor"),
					"{} base profile keeps its base icon",
					Profile.Name
				);
			}
		}

		let Features = |Name:&str| {
			Profiles
				.iter()
				.find(|Each| Each.Name == Name)
				.unwrap_or_else(|| panic!("profile {Name} resolves"))
				.Features
				.clone()
		};

		assert_eq!(
			Features("debug-electron"),
			vec!["DevLog".to_string()],
			"debug-electron has DevLog but no route branch or Reactor"
		);

		assert_eq!(
			Features("debug-electron-reactor"),
			vec!["ReactorBackend".to_string(), "DevLog".to_string()],
			"debug-electron-reactor adds ReactorBackend to the same route features"
		);

		for Feature in ["RouteWindow", "RouteIPC", "RouteCocoon", "DevLog"] {
			assert!(
				Features("debug-mountain").contains(&Feature.to_string()),
				"debug-mountain selects {Feature}"
			);
		}

		for Feature in ["RouteServer", "RouteWindow", "DevLog"] {
			assert!(
				Features("debug-server").contains(&Feature.to_string()),
				"debug-server selects {Feature}"
			);
		}

		for Feature in ["RouteServer", "RouteWindow"] {
			assert!(
				Features("production-server").contains(&Feature.to_string()),
				"production-server selects {Feature}"
			);
		}

		assert!(
			!Features("production-server").contains(&"DevLog".to_string()),
			"production-server has no DevLog"
		);

		assert!(
			Features("web-browser").contains(&"RouteServer".to_string()),
			"web-browser selects RouteServer"
		);

		assert!(
			!Features("web-browser").contains(&"ReactorBackend".to_string())
		);

		assert!(
			Features("web-browser-reactor")
				.contains(&"ReactorBackend".to_string())
		);

		assert!(
			Profiles.iter().any(|Each| {
				Each.Name == "debug-electron"
					&& Each.Cargo_Profile == "dev"
					&& Each.Environment.get("LandPreset").map(String::as_str)
						== Some("Electron")
			}),
			"debug-electron resolves Electron and dev"
		);

		assert!(
			Profiles.iter().any(|Each| {
				Each.Name == "production-server"
					&& Each.Cargo_Profile == "release"
					&& Each.Environment.get("LandPreset").map(String::as_str)
						== Some("Server")
			}),
			"production-server resolves Server and release"
		);
	}

	#[test]
	fn Generated_Config_Selects_Profile_And_Env() {
		let Root = Land_Root();

		let Pairings = Source::Fn(&Root).expect("pairing source parses");

		let Config =
			Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
				.expect("land configuration parses");

		let Profiles = Resolve::All(&Root, &Config, &Pairings)
			.expect("every route profile resolves");

		let Profile = Profiles
			.iter()
			.find(|Each| Each.Name == "debug-electron")
			.expect("debug-electron resolves");

		let Text = Render::Profile::Fn(Profile).expect("profile renders");

		assert!(Text.contains("[build]"), "build table");

		assert!(
			Text.contains("profile = \"dev\""),
			"compiler profile selected"
		);

		assert!(
			Text.contains("LandPreset = \"Electron\""),
			"route preset exported"
		);

		assert!(
			!Text.contains("ReactorBackend"),
			"base profile stays non-Reactor"
		);

		assert!(!Text.contains("IconVariant = \"reactor\""));

		let Reactor_Profile = Profiles
			.iter()
			.find(|Each| Each.Name == "debug-electron-reactor")
			.expect("debug-electron-reactor resolves");

		let Reactor_Text = Render::Profile::Fn(Reactor_Profile)
			.expect("reactor profile renders");

		assert!(
			Reactor_Text.contains("CargoFeatures = \"ReactorBackend,DevLog\""),
			"Reactor variation exports its Cargo features"
		);

		assert!(
			Reactor_Text.contains("IconVariant = \"reactor\""),
			"Reactor variation exports the Reactor icon identity"
		);

		let Aliases = Render::Aliases::Fn(&Profiles).expect("aliases render");

		assert!(
			Aliases.contains("land-debug-electron = \"--config .config/land/generated/profiles/debug-electron.toml build -p Mountain --features DevLog\""),

			"alias selects the generated config"
		);

		assert!(
			Aliases.contains("land-check-debug-electron = \"--config .config/land/generated/profiles/debug-electron.toml check -p Mountain --features DevLog\""),

			"check alias selects the generated config"
		);

		assert!(
			Aliases.contains("land-debug-electron-reactor = \"--config .config/land/generated/profiles/debug-electron-reactor.toml build -p Mountain --features ReactorBackend,DevLog\""),

			"Reactor variation has its own build alias"
		);

		assert!(
			Aliases.contains("land-check-debug-electron-reactor = \"--config .config/land/generated/profiles/debug-electron-reactor.toml check -p Mountain --features ReactorBackend,DevLog\""),

			"Reactor variation has its own check alias"
		);

		let Pairings =
			Render::Pairings::Fn(&Profiles).expect("pairings render");

		assert!(
			Pairings.contains("features = \"ReactorBackend,DevLog\""),
			"pairings manifest publishes the Reactor variation features"
		);

		assert!(Pairings.contains("[pair.debug-electron-reactor]"));

		let Mountain = Profiles
			.iter()
			.find(|Each| Each.Name == "debug-mountain")
			.expect("debug-mountain resolves");

		let Mountain_Alias = format!(
			"land-debug-mountain = \"--config .config/land/generated/profiles/debug-mountain.toml build -p Mountain --features {}\"",
			Mountain.Features.join(",")
		);

		assert!(
			Aliases.contains(&Mountain_Alias),
			"debug-mountain alias carries its route features"
		);
	}

	#[test]
	fn Generated_Profile_Files_Are_Current() {
		let Root = Land_Root();

		let Changed = Fn(&Root, true).expect("generated profiles are readable");

		assert!(
			!Changed,
			"run `Maintain Codegen Profiles` to refresh .config/land/generated"
		);
	}
}
