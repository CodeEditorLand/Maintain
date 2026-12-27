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

	let Config = M!((Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())) |> Context("Land configuration"))?;

	let Resolved = Resolve::All(LandRoot, &Config, &Pairings)?;

	let Warnings = Validate::Fn(LandRoot, &Config, &Resolved)?;

	for Warning in Warnings {
		Hosted::BestEffort_Stderr!("profile matrix warning: {Warning}\n");
	}

	let Profiles_Dir = LandRoot.join(".config/land/generated/profiles");

	let mut Outputs:Vec<(PathBuf, String)> = Vec::new();

	for Profile in &Resolved {
		Outputs.push((
			Profiles_Dir.join(format!("{}.toml", Profile.Name)),
			Render::Profile::Fn(Profile)?,
		));
	}

	Outputs.push((
		LandRoot.join(".config/land/generated/pairings.toml"),
		Render::Pairings::Fn(&Resolved)?,
	));

	Outputs.push((
		LandRoot.join(".config/land/generated/aliases.toml"),
		Render::Aliases::Fn(&Resolved)?,
	));

	Outputs.push((
		LandRoot.join(".config/land/generated/Profile_Descriptors.rs"),
		Render::Descriptors::Fn(&Resolved),
	));

	let Expected:BBTreeSet<String> =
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
		if std::fs::read_to_string(Path).ok().as_deref() != Some(Text.as_str())
		{
			Changed = true;
		}
	}

	if DryRun {
		return Ok(Changed);
	}

	M!((std::fs::create_dir_all(&Profiles_Dir)) |> Context(Profiles_Dir.display()))?;

	for Path in Stale {
		M!((std::fs::remove_file(&Path)) |> Context(Path.display()))?;
	}

	for (Path, Text) in &Outputs {
		if std::fs::read_to_string(Path).ok().as_deref() == Some(Text.as_str())
		{
			continue;
		}

		M!((std::fs::write(Path, Text)) |> Context(Path.display()))?;
	}

	Ok(Changed)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use crate::{
	Configuration,
	Template::Profiles::{Render, Resolve, Source, Validate},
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

		assert_eq!(
			Features("debug-headless-reactor"),
			vec![
				"ReactorBackend".to_string(),
				"RouteCocoon".to_string(),
				"RestReactorBuild".to_string(),
				"DevLog".to_string(),
			],
			"Rest-kind Reactor variations select RestReactorBuild before DevLog"
		);

		assert_eq!(
			Features("production-headless-reactor"),
			vec![
				"ReactorBackend".to_string(),
				"RouteCocoon".to_string(),
				"RestReactorBuild".to_string(),
			],
			"release Rest-kind Reactor variations select RestReactorBuild"
		);

		assert_eq!(
			Features("debug-browser-bundled-reactor"),
			vec![
				"ReactorBackend".to_string(),
				"RestReactorBuild".to_string(),
				"DevLog".to_string(),
			],
			"a Rest-kind Reactor variation with no route gates still selects RestReactorBuild"
		);

		for Name in [
			"debug-electron",
			"debug-electron-reactor",
			"debug-electron-bundled",
			"debug-electron-bundled-reactor",
			"debug-mountain-reactor",
			"web-browser",
			"debug-headless",
		] {
			assert!(
				!Features(Name).contains(&"RestReactorBuild".to_string()),
				"{Name} must not select the Rest-only Reactor gate"
			);
		}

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

		let Text = Render::Profile::Fn(
			Profiles
				.iter()
				.find(|Each| Each.Name == "debug-electron")
				.expect("debug-electron resolves"),
		)
		.expect("profile renders");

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

		let Reactor_Text = Render::Profile::Fn(
			Profiles
				.iter()
				.find(|Each| Each.Name == "debug-electron-reactor")
				.expect("debug-electron-reactor resolves"),
		)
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

		assert!(
			Aliases.contains("land-debug-headless-reactor = \"--config .config/land/generated/profiles/debug-headless-reactor.toml build -p Rest --features RestReactorBuild\""),

			"Rest-kind Reactor alias builds Rest with its own Reactor gate"
		);

		assert!(
			Aliases.contains("land-check-debug-headless-reactor = \"--config .config/land/generated/profiles/debug-headless-reactor.toml check -p Rest --features RestReactorBuild\""),

			"Rest-kind Reactor check alias checks Rest with its own Reactor gate"
		);

		assert!(
			Aliases.contains("land-web-browser = \"--config .config/land/generated/profiles/web-browser.toml build -p Rest\""),

			"Rest-kind base alias builds the Rest server without Mountain features"
		);

		assert!(
			Aliases.contains("land-debug-electron-bundled-reactor = \"--config .config/land/generated/profiles/debug-electron-bundled-reactor.toml build -p Mountain --features ReactorBackend,DevLog\""),

			"Electron profiles keep the Tauri/Mountain alias and never select RestReactorBuild"
		);

		let Pairings =
			Render::Pairings::Fn(&Profiles).expect("pairings render");

		assert!(
			Pairings.contains("features = \"ReactorBackend,DevLog\""),
			"pairings manifest publishes the Reactor variation features"
		);

		assert!(Pairings.contains("[pair.debug-electron-reactor]"));

		assert!(
			Pairings.contains(
				"features = \"ReactorBackend,RouteCocoon,RestReactorBuild,DevLog\""
			),
			"pairings manifest publishes the Rest Reactor gate in the canonical position"
		);

		assert!(
			Pairings.contains("package = \"Rest\"")
				&& Pairings.contains("alias_features = \"RestReactorBuild\""),
			"pairings manifest names the Rest alias package and its Rest-only features"
		);

		assert!(
			Aliases.contains(&format!(
			"land-debug-mountain = \"--config .config/land/generated/profiles/debug-mountain.toml build -p Mountain --features {}\"",

			Profiles
			.iter()
			.find(|Each| Each.Name == "debug-mountain")
			.expect("debug-mountain resolves").Features.join(",")
		)),

			"debug-mountain alias carries its route features"
		);
	}

	#[test]
	fn Generated_Profile_Files_Are_Current() {
		assert!(
			!Fn(&Land_Root(), true).expect("generated profiles are readable"),
			"run `Maintain Codegen Profiles` to refresh .config/land/generated"
		);
	}
}
