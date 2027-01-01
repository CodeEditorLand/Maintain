//! # Template::Profiles::Project: write the generated profile configs and pairings

/// Project the generated profile configs, pairing manifest and alias table.
///
/// # Errors
///
/// Returns an error when the authored source, route table or configuration
/// cannot be read, a profile cannot be resolved or rendered, or a generated
/// file cannot be written or removed.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> Result<bool, String> {
	let Pairings = Source::Fn(LandRoot)?;

	let Config = M!((Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())) |> Context("Land configuration"))?;

	let Resolved = Resolve::All(LandRoot, &Config, &Pairings)?;

	let Warnings = Validate::Fn(LandRoot, &Config, &Resolved)?;

	for Warning in Warnings {
		Hosted::BestEffort_Stderr!("profile matrix warning: {Warning}\n");
	}

	let Profiles_Dir = LandRoot.join(
		Common::Profile::Layout::Build::GeneratedProfilesDirectory::Const,
	);

	let Expected: BBTreeSet<String> =
		Resolved.iter().map(|Each| format!("{}.toml", Each.Name)).collect();

	let mut Stale: Vec<PathBuf> = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&Profiles_Dir) {
		let Name = Entry
			.file_name()
			.map(|Each| Each.to_string_lossy().to_string())
			.unwrap_or_default();

		if Name.ends_with(".toml") && !Expected.contains(&Name) {
			Stale.push(Entry);
		}
	}

	let mut Changed = !Stale.is_empty();

	if !DryRun {
		M!((std::fs::create_dir_all(&Profiles_Dir)) |> Context(Profiles_Dir.display()))?;

		for Path in Stale {
			M!((std::fs::remove_file(&Path)) |> Context(Path.display()))?;
		}
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	for Profile in &Resolved {
		let Path = Profiles_Dir.join(format!("{}.toml", Profile.Name));

		let At = ::TemplateCore::Stage::At(LandRoot, &Path);

		let Each = ::TemplateCore::Stage::Project_Text(
			LandRoot,
			&Manager,
			&format!("profile/{}", Profile.Name),
			&At,
			&Digest::Profile(Profile),
			DryRun,
			|| Render::Profile::Fn(Profile),
		)?;

		Changed = Changed || Each;
	}

	let Pairings_Path = LandRoot
		.join(Common::Profile::Layout::Build::GeneratedPairingsFile::Const);

	let Each = ::TemplateCore::Stage::Project_Text(
		LandRoot,
		&Manager,
		"pairings",
		&::TemplateCore::Stage::At(LandRoot, &Pairings_Path),
		&Digest::Pairings(&Resolved),
		DryRun,
		|| Render::Pairings::Fn(&Resolved),
	)?;

	Changed = Changed || Each;

	let Aliases_Path = LandRoot
		.join(Common::Profile::Layout::Build::GeneratedAliasesFile::Const);

	let Each = ::TemplateCore::Stage::Project_Text(
		LandRoot,
		&Manager,
		"aliases",
		&::TemplateCore::Stage::At(LandRoot, &Aliases_Path),
		&Digest::Aliases(&Resolved),
		DryRun,
		|| Render::Aliases::Fn(&Resolved),
	)?;

	Changed = Changed || Each;

	let Descriptors_Path = LandRoot.join(
		Common::Profile::Layout::Build::GeneratedProfileDescriptorsFile::Const,
	);

	let Each = ::TemplateCore::Stage::Project_Text(
		LandRoot,
		&Manager,
		"descriptors",
		&::TemplateCore::Stage::At(LandRoot, &Descriptors_Path),
		&Digest::Descriptors(&Resolved),
		DryRun,
		|| Ok(Render::Descriptors::Fn(&Resolved)),
	)?;

	Changed = Changed || Each;

	let Each = crate::Template::EnvironmentLayerDescriptor::Project::Fn(
		LandRoot, DryRun,
	)?;

	Changed = Changed || Each;

	Ok(Changed)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use crate::{
	Configuration,
	Template::Profiles::{Digest, Render, Resolve, Source, Validate},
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

		assert!(!Profiles.is_empty());

		let mut Names = bbtree::unsync::BBTreeSet::new();

		for Profile in &Profiles {
			assert!(
				Names.insert(Profile.Name.as_str()),
				"duplicate profile {}",
				Profile.Name
			);
		}

		let Reactor_Count = Profiles
			.iter()
			.filter(|Each| Each.Name.ends_with("-reactor"))
			.count();

		assert_eq!(
			Reactor_Count,
			Profiles.len() - Reactor_Count,
			"every base route profile has exactly one Reactor variation"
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

			assert_eq!(
				Profile.Features.first().map(String::as_str),
				Some("FeatureCore"),
				"{} composes the unified feature core",
				Profile.Name
			);

			if Profile.Name.ends_with("-reactor") {
				assert_eq!(
					Profile.Features.get(1).map(String::as_str),
					Some("ReactorBackend"),
					"{} adds ReactorBackend after FeatureCore",
					Profile.Name
				);

				assert!(
					Profile.Environment.get("CargoFeatures").is_some_and(
						|Each| Each.starts_with("FeatureCore,ReactorBackend")
					),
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

		let Features = |Name: &str| {
			Profiles
				.iter()
				.find(|Each| Each.Name == Name)
				.unwrap_or_else(|| panic!("profile {Name} resolves"))
				.Features
				.clone()
		};

		let Route_Features = |Name: &str| {
			Profiles
				.iter()
				.find(|Each| Each.Name == Name)
				.unwrap_or_else(|| panic!("profile {Name} resolves"))
				.Route_Features
				.clone()
		};

		let Route_Gates = [
			"RouteServer",
			"RouteWindow",
			"RouteEmbedded",
			"RouteIPC",
			"RouteCocoon",
		];

		// Every flavor and both plans compile the same unified core; the only
		// compiled differences are the Reactor plan, the Rest Reactor gate and
		// the debug gates (`DevLog` everywhere, plus Mountain-only
		// `DebugREPL`). Rest-kind (Browser/Node) debug profiles never claim
		// `DebugREPL`. Flavor routing lives in the generated `Route_Features`
		// adapter (the runtime-active route branches).
		for Profile in &Profiles {
			let mut Expected = vec![String::from("FeatureCore")];

			let Rest_Kind =
				matches!(Profile.Shell.as_str(), "Browser" | "Node");

			if Profile.Reactor {
				Expected.push(String::from("ReactorBackend"));
			}

			if Profile.Reactor && Rest_Kind {
				Expected.push(String::from("RestReactorBuild"));
			}

			if Profile.DevLog {
				if !Rest_Kind {
					Expected.push(String::from("DebugREPL"));
				}

				Expected.push(String::from("DevLog"));
			}

			assert_eq!(
				Profile.Features, Expected,
				"{} composes the same unified core plus its plan, Rest gate and debug gates (Mountain DebugREPL only)",
				Profile.Name
			);

			assert!(
				Profile
					.Route_Features
					.iter()
					.all(|Feature| Route_Gates.contains(Feature)),
				"{} Route_Features is the runtime route-branch adapter",
				Profile.Name
			);
		}

		assert_eq!(
			Features("debug-electron"),
			vec![
				"FeatureCore".to_string(),
				"DebugREPL".to_string(),
				"DevLog".to_string(),
			],
			"debug-electron compiles the unified core, DebugREPL and DevLog, with no Reactor plan"
		);

		assert_eq!(
			Features("debug-electron-reactor"),
			vec![
				"FeatureCore".to_string(),
				"ReactorBackend".to_string(),
				"DebugREPL".to_string(),
				"DevLog".to_string(),
			],
			"debug-electron-reactor adds ReactorBackend to the same unified core"
		);

		assert_eq!(
			Features("debug-mountain"),
			vec![
				"FeatureCore".to_string(),
				"DebugREPL".to_string(),
				"DevLog".to_string(),
			],
			"debug-mountain compiles the same unified core, DebugREPL and DevLog"
		);

		for Feature in ["RouteWindow", "RouteIPC", "RouteCocoon"] {
			assert!(
				Route_Features("debug-mountain").contains(&Feature),
				"debug-mountain activates the {Feature} runtime branch"
			);
		}

		assert_eq!(
			Features("debug-server"),
			vec![
				"FeatureCore".to_string(),
				"DebugREPL".to_string(),
				"DevLog".to_string(),
			],
			"debug-server compiles the same unified core, DebugREPL and DevLog"
		);

		for Feature in ["RouteServer", "RouteWindow"] {
			assert!(
				Route_Features("debug-server").contains(&Feature),
				"debug-server activates the {Feature} runtime branch"
			);
		}

		assert_eq!(
			Features("production-server"),
			vec!["FeatureCore".to_string()],
			"production-server compiles the unified core without DevLog or Reactor"
		);

		for Feature in ["RouteServer", "RouteWindow"] {
			assert!(
				Route_Features("production-server").contains(&Feature),
				"production-server activates the {Feature} runtime branch"
			);
		}

		assert!(
			!Route_Features("production-server").contains(&"RouteCocoon"),
			"production-server keeps the Cocoon runtime branch inactive"
		);

		assert!(
			!Features("production-server").contains(&"DevLog".to_string()),
			"production-server has no DevLog"
		);

		assert!(
			!Features("production-server").contains(&"DebugREPL".to_string()),
			"production-server has no DebugREPL research-preview gate"
		);

		assert!(
			Route_Features("web-browser").contains(&"RouteServer"),
			"web-browser activates the RouteServer runtime branch"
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
				"FeatureCore".to_string(),
				"ReactorBackend".to_string(),
				"RestReactorBuild".to_string(),
				"DevLog".to_string(),
			],
			"Rest-kind Reactor variations select RestReactorBuild before DevLog and never claim Mountain-only DebugREPL"
		);

		assert_eq!(
			Features("production-headless-reactor"),
			vec![
				"FeatureCore".to_string(),
				"ReactorBackend".to_string(),
				"RestReactorBuild".to_string(),
			],
			"release Rest-kind Reactor variations select RestReactorBuild"
		);

		assert_eq!(
			Features("debug-browser-bundled-reactor"),
			vec![
				"FeatureCore".to_string(),
				"ReactorBackend".to_string(),
				"RestReactorBuild".to_string(),
				"DevLog".to_string(),
			],
			"a Rest-kind Reactor variation still selects the unified core, RestReactorBuild and DevLog, without DebugREPL"
		);

		for Name in [
			"debug-browser-bundled",
			"debug-browser-bundled-reactor",
			"debug-grove-web",
			"debug-grove-web-reactor",
			"debug-headless",
			"debug-headless-reactor",
			"debug-server-node",
			"debug-server-node-reactor",
		] {
			assert!(
				!Features(Name).contains(&"DebugREPL".to_string()),
				"{Name} is Rest-kind and must not claim Mountain-only DebugREPL"
			);

			assert!(
				Features(Name).contains(&"DevLog".to_string()),
				"{Name} keeps DevLog"
			);
		}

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

		let Aliases = Render::Aliases::Fn(&Profiles).expect("aliases render");

		for Profile in &Profiles {
			let Text = Render::Profile::Fn(Profile).expect("profile renders");

			assert!(Text.contains("[build]"), "{}", Profile.Name);

			assert!(
				Aliases
					.contains(&format!("land-{} = \"--config", Profile.Name)),
				"{}",
				Profile.Name
			);

			assert!(
				Aliases.contains(&format!(
					"land-check-{} = \"--config",
					Profile.Name
				)),
				"{}",
				Profile.Name
			);

			let Rest_Kind =
				matches!(Profile.Shell.as_str(), "Browser" | "Node");

			if Profile.Name.ends_with("-reactor") {
				assert!(Profile.Reactor);

				if Rest_Kind {
					assert!(!Text.contains("AirFeatures"), "{}", Profile.Name);

					assert!(
						!Text.contains("LAND_REACTOR_INDEXING"),
						"{}",
						Profile.Name
					);

					assert!(!Text.contains("DebugREPL"), "{}", Profile.Name);
				} else {
					assert!(
						Text.contains("ReactorBackend"),
						"{}",
						Profile.Name
					);

					assert!(
						Text.contains("LAND_REACTOR_INDEXING"),
						"{}",
						Profile.Name
					);
				}
			} else {
				assert!(!Profile.Reactor);

				assert!(
					!Text.contains("LAND_REACTOR_INDEXING"),
					"{}",
					Profile.Name
				);
			}
		}
	}
}
