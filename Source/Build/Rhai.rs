//! # Build::Rhai: dynamic configuration by script
//!
//! ## What this is
//!
//! A Rhai engine configured for build scripts, the utility functions those
//! scripts may call, the runner that executes a profile's script, and the
//! resolver that merges the environment layers it produces.
//!
//! ## Why it exists
//!
//! A profile may name a script that computes environment variables at build
//! time, so the build can be customised without recompiling Maintain. One
//! engine and one runner mean every profile's script sees the same
//! functions and returns the same shape.
//!
//! ## What it refuses
//!
//! - A second engine: `Engine::Fn` configures the one scripts run on.
//! - A silent script failure: the runner reports it in the result.
//! - An unbounded run: depth and operation limits are set explicitly.
//!
//! Schema index: `Rhai` declares the script engine and its runner.

pub mod Engine;

pub mod Environment;

pub mod Register;

pub mod Run;

#[cfg(test)]
mod Tests {

	use std::collections::HashMap;

	use crate::{
		Build::Rhai::{Engine, Run, Run::Outcome},
		Configuration,
	};

	/// The Land workspace root, resolved exactly as the binary resolves it.
	fn LandRoot() -> String {
		crate::Runtime::Root::Resolve::Fn()
			.expect("the workspace root")
			.display()
			.to_string()
	}

	/// The variables each profile's script must produce.
	fn ExpectedEnvironmentVariables(
		Name:&str,
	) -> Vec<(&'static str, &'static str)> {
		match Name {
			"debug" => {
				vec![
					("Debug", "true"),
					("Browser", "true"),
					("Bundle", "true"),
					("Clean", "true"),
					("Compile", "false"),
					("NODE_ENV", "development"),
					("NODE_VERSION", "22"),
					("NODE_OPTIONS", "--max-old-space-size=16384"),
					("RUST_LOG", "debug"),
					("AIR_LOG_JSON", "false"),
					("AIR_LOG_FILE", ""),
					("Dependency", "Microsoft/VSCode"),
				]
			},

			"production" => {
				vec![
					("Debug", "false"),
					("Browser", "false"),
					("Bundle", "true"),
					("Clean", "true"),
					("Compile", "true"),
					("NODE_ENV", "production"),
					("NODE_VERSION", "22"),
					("NODE_OPTIONS", "--max-old-space-size=8192"),
					("RUST_LOG", "info"),
					("AIR_LOG_JSON", "false"),
					("Dependency", "Microsoft/VSCode"),
				]
			},

			"release" => {
				vec![
					("Debug", "false"),
					("Browser", "false"),
					("Bundle", "true"),
					("Clean", "true"),
					("Compile", "true"),
					("NODE_ENV", "production"),
					("NODE_VERSION", "22"),
					("NODE_OPTIONS", "--max-old-space-size=8192"),
					("RUST_LOG", "warn"),
					("AIR_LOG_JSON", "false"),
					("Dependency", "Microsoft/VSCode"),
				]
			},

			_ => vec![],
		}
	}

	/// Load the configuration, resolve one profile's script, and run it.
	fn ProfileScript(Name:&str) -> Option<Outcome::Struct> {
		let Config = Configuration::Load::Workspace::Fn(&LandRoot())
			.expect("Failed to load configuration");

		let Profile = Configuration::Profile::Get::Fn(&Config, Name)
			.expect("Profile not found in configuration");

		let ScriptPath = Profile
			.RhaiScript
			.as_ref()
			.expect("No Rhai script defined for the profile");

		let FullPath =
			std::path::Path::new(&LandRoot()).join(".vscode").join(ScriptPath);

		match FullPath.exists() {
			true => {},

			false => {
				return None;
			},
		}

		let Engine = Engine::Fn();

		let Context = Run::Context::Struct {
			ProfileName:Name.to_string(),

			Cwd:".".to_string(),

			ManifestDir:".".to_string(),

			TargetTriple:None,

			WorkbenchType:None,

			Features:HashMap::new(),
		};

		Some(
			Run::Fn(&Engine, FullPath.to_str().unwrap(), &Context)
				.expect("Script execution should succeed"),
		)
	}

	#[test]
	fn test_config_loader_load() {
		let Loaded = Configuration::Load::Workspace::Fn(&LandRoot());

		assert!(
			Loaded.is_ok(),
			"Loading the configuration should succeed: {:?}",
			Loaded.err()
		);

		let Config = Loaded.unwrap();

		assert_eq!(Config.Version, "1.2.0", "Configuration version");

		assert!(
			!Config.Profiles.is_empty(),
			"Configuration should have at least one profile"
		);

		assert!(Config.Profiles.contains_key("debug"), "Debug profile");

		assert!(
			Config.Profiles.contains_key("production"),
			"Production profile"
		);

		assert!(Config.Profiles.contains_key("release"), "Release profile");

		assert!(
			Config.Templates.is_some(),
			"Configuration should define templates"
		);
	}

	#[test]
	fn test_config_loader_get_profile_debug() {
		let Config = Configuration::Load::Workspace::Fn(&LandRoot())
			.expect("Failed to load configuration");

		let Profile = Configuration::Profile::Get::Fn(&Config, "debug");

		assert!(Profile.is_some(), "Debug profile should exist");

		let DebugProfile = Profile.unwrap();

		assert!(
			DebugProfile.Description.is_some(),
			"Debug profile should have a description"
		);

		assert!(
			DebugProfile.Environment.is_some(),
			"Debug profile should define environment variables"
		);

		assert!(
			DebugProfile.RhaiScript.is_some(),
			"Debug profile should define a Rhai script"
		);

		let DebugEnvironmentVariable =
			DebugProfile.Environment.as_ref().unwrap();

		assert_eq!(
			DebugEnvironmentVariable.get("Debug"),
			Some(&"true".to_string())
		);

		assert_eq!(
			DebugEnvironmentVariable.get("NODE_ENV"),
			Some(&"development".to_string())
		);

		assert_eq!(
			DebugEnvironmentVariable.get("RUST_LOG"),
			Some(&"debug".to_string())
		);
	}

	#[test]
	fn test_resolve_profile_env_debug() {
		let Config = Configuration::Load::Workspace::Fn(&LandRoot())
			.expect("Failed to load configuration");

		let EnvironmentVariables =
			Configuration::Profile::Environment::Fn(&Config, "debug");

		assert_eq!(
			EnvironmentVariables.get("Debug"),
			Some(&"true".to_string())
		);

		assert_eq!(
			EnvironmentVariables.get("NODE_ENV"),
			Some(&"development".to_string())
		);

		assert!(
			EnvironmentVariables.contains_key("MOUNTAIN_DIR"),
			"Template variable should be present"
		);
	}

	#[test]
	fn test_execute_profile_script_debug() {
		let Outcome = ProfileScript("debug").expect("Script file not found");

		assert!(Outcome.Success, "Script execution should report success");

		assert!(Outcome.Error.is_none(), "Script should not report an error");

		assert!(
			!Outcome.EnvironmentVariables.is_empty(),
			"Script should return environment variables"
		);

		for (Key, Expected) in ExpectedEnvironmentVariables("debug") {
			let Actual = Outcome
				.EnvironmentVariables
				.get(Key)
				.map(|Value| Value.as_str());

			assert_eq!(
				Actual,
				Some(Expected),
				"Env var '{}' should be '{}', got {:?}",
				Key,
				Expected,
				Actual
			);
		}
	}

	#[test]
	fn test_execute_profile_script_production() {
		let Outcome =
			ProfileScript("production").expect("Script file not found");

		assert!(Outcome.Success, "Script execution should report success");

		assert!(Outcome.Error.is_none(), "Script should not report an error");

		for (Key, Expected) in ExpectedEnvironmentVariables("production") {
			let Actual = Outcome
				.EnvironmentVariables
				.get(Key)
				.map(|Value| Value.as_str());

			assert_eq!(
				Actual,
				Some(Expected),
				"Env var '{}' should be '{}', got {:?}",
				Key,
				Expected,
				Actual
			);
		}
	}

	#[test]
	fn test_execute_profile_script_release() {
		let Outcome = ProfileScript("release").expect("Script file not found");

		assert!(Outcome.Success, "Script execution should report success");

		assert!(Outcome.Error.is_none(), "Script should not report an error");

		for (Key, Expected) in ExpectedEnvironmentVariables("release") {
			let Actual = Outcome
				.EnvironmentVariables
				.get(Key)
				.map(|Value| Value.as_str());

			assert_eq!(
				Actual,
				Some(Expected),
				"Env var '{}' should be '{}', got {:?}",
				Key,
				Expected,
				Actual
			);
		}
	}

	#[test]
	fn test_execute_profile_script_bundler_preparation() {
		let Outcome = ProfileScript("bundler-preparation");

		let Outcome = match Outcome {
			Some(Found) => Found,

			None => {
				return;
			},
		};

		assert!(Outcome.Success, "Script execution should report success");

		assert!(
			!Outcome.EnvironmentVariables.is_empty(),
			"Script should return environment variables"
		);

		assert_eq!(
			Outcome.EnvironmentVariables.get("BUNDLER_TYPE"),
			Some(&"swc".to_string())
		);

		assert_eq!(
			Outcome.EnvironmentVariables.get("SWC_TARGET"),
			Some(&"esnext".to_string())
		);
	}

	#[test]
	fn test_execute_profile_script_swc_bundle() {
		let Outcome = ProfileScript("swc-bundle");

		let Outcome = match Outcome {
			Some(Found) => Found,

			None => {
				return;
			},
		};

		assert!(Outcome.Success, "Script execution should report success");

		assert!(
			!Outcome.EnvironmentVariables.is_empty(),
			"Script should return environment variables"
		);

		assert_eq!(
			Outcome.EnvironmentVariables.get("BUNDLER_TYPE"),
			Some(&"swc".to_string())
		);

		assert_eq!(
			Outcome.EnvironmentVariables.get("NODE_ENV"),
			Some(&"production".to_string())
		);
	}

	#[test]
	fn test_execute_profile_script_oxc_bundle() {
		let Outcome = ProfileScript("oxc-bundle");

		let Outcome = match Outcome {
			Some(Found) => Found,

			None => {
				return;
			},
		};

		assert!(Outcome.Success, "Script execution should report success");

		assert!(
			!Outcome.EnvironmentVariables.is_empty(),
			"Script should return environment variables"
		);

		assert_eq!(
			Outcome.EnvironmentVariables.get("BUNDLER_TYPE"),
			Some(&"oxc".to_string())
		);

		assert_eq!(
			Outcome.EnvironmentVariables.get("NODE_ENV"),
			Some(&"production".to_string())
		);
	}

	#[test]
	fn test_env_vars_match_static_config() {
		let Config = Configuration::Load::Workspace::Fn(&LandRoot())
			.expect("Failed to load configuration");

		for Name in &["debug", "production", "release"] {
			let Outcome = ProfileScript(Name);

			let Outcome = match Outcome {
				Some(Found) => Found,

				None => {
					continue;
				},
			};

			let Static = Configuration::Profile::Environment::Fn(&Config, Name);

			match Static.get("Debug") {
				Some(Expected) => {
					assert_eq!(
						Outcome.EnvironmentVariables.get("Debug"),
						Some(Expected),
						concat!(
							"Debug should match between the static ",
							"config and the script for '{}'"
						),
						Name
					);
				},

				None => {},
			}
		}
	}
}
