//! # Build::Rhai::Run: execute one profile's script
//!
//! ## What this is
//!
//! Compiles a profile's Rhai script, pushes the context into a scope, runs
//! it, and reads back the environment variables, feature flags, workbench
//! recommendation, continuation flag and post-build output the script
//! defined.
//!
//! ## Why it exists
//!
//! A script failure must not abort the build by itself: the caller reads
//! `PreBuildContinue` and decides. One runner means every optional script
//! function is read the same way, and an absent one keeps its default.
//!
//! ## What it refuses
//!
//! - A panic on a script error: the error is a value on the outcome.
//! - A missing script: an absent file is an error, not an empty run.
//! - A hidden function: each script-facing name is stated once.
//!
//! Implementation detail: `LoadScript`, `CreateEngine`, `CreateScope`,
//! `ExtractEnvironmentMap` and `ExtractFeatureMap` are the steps `Fn` performs
//! and its own test calls, and no other definition calls them.

use std::{collections::HashMap, path::Path};

use rhai::{AST, Dynamic, Engine, Scope};

pub mod Context;

pub mod Outcome;

/// Execute a profile's Rhai script and return what it produced.
pub fn Fn(
	Engine:&Engine,

	ScriptPath:&str,

	Context:&Context::Struct,
) -> Result<Outcome::Struct, String> {
	let Program = LoadScript(Engine, ScriptPath)?;

	let mut Scope = CreateScope(Context);

	let Execution = Engine.run_ast_with_scope(&mut Scope, &Program);

	let mut Result = Outcome::Struct {
		EnvironmentVariables:HashMap::new(),

		Success:Execution.is_ok(),

		Error:None,

		PreBuildContinue:true,

		PostBuildOutput:None,

		Features:HashMap::new(),

		Workbench:None,
	};

	match Execution {
		Ok(_) => {},

		Err(Cause) => {
			Result.Error = Some(Cause.to_string());

			Result.PreBuildContinue = false;

			return Ok(Result);
		},
	}

	// Extract the environment variables the script returned.
	match Engine.call_fn(&mut Scope, &Program, "get_env_vars", ()) {
		Ok(EnvironmentMap) => {
			Result.EnvironmentVariables = ExtractEnvironmentMap(EnvironmentMap);
		},

		Err(_) => {},
	}

	// Extract the feature flags, when the function exists.
	match Engine.call_fn(&mut Scope, &Program, "get_features", ()) {
		Ok(FeatureMap) => {
			Result.Features = ExtractFeatureMap(FeatureMap);
		},

		Err(_) => {},
	}

	// Extract the workbench type, when the function exists.
	match Engine.call_fn::<String>(&mut Scope, &Program, "get_workbench", ()) {
		Ok(Workbench) => {
			Result.Workbench = Some(Workbench);
		},

		Err(_) => {},
	}

	// Read whether the pre-build steps should continue.
	match Engine.call_fn::<bool>(&mut Scope, &Program, "pre_build_continue", ())
	{
		Ok(Continue) => {
			Result.PreBuildContinue = Continue;
		},

		Err(_) => {},
	}

	// Read the post-build output, when the function exists.
	match Engine.call_fn::<String>(
		&mut Scope,
		&Program,
		"post_build_output",
		(),
	) {
		Ok(Output) => {
			Result.PostBuildOutput = Some(Output);
		},

		Err(_) => {},
	}

	Ok(Result)
}

/// Load and compile a Rhai script.
fn LoadScript(Engine:&Engine, ScriptPath:&str) -> Result<AST, String> {
	match Path::new(ScriptPath).exists() {
		true => {},

		false => {
			return Err(format!("Script file not found: {}", ScriptPath));
		},
	}

	let Content = std::fs::read_to_string(ScriptPath)
		.map_err(|Cause| format!("Failed to read script: {}", Cause))?;

	let Program = Engine
		.compile(&Content)
		.map_err(|Cause| format!("Failed to compile script: {}", Cause))?;

	Ok(Program)
}

/// Build a Rhai engine configured for build scripts.
fn CreateEngine() -> Engine {
	let mut Engine = Engine::new();

	// Register the functions a build script may call.
	Engine.register_fn("env", |Name:&str| -> String {
		std::env::var(Name).unwrap_or_default()
	});

	Engine.register_fn("env_or", |Name:&str, Default:&str| -> String {
		std::env::var(Name).unwrap_or_else(|_| Default.to_string())
	});

	Engine.register_fn("set_env", |Name:&str, Value:&str| {
		// Safety: setting a variable in a build script only modifies the
		// process environment map, which does not violate memory safety.
		unsafe {
			std::env::set_var(Name, Value);
		}
	});

	Engine.register_fn("log", |Message:&str| {
		println!("[Rhai] {}", Message);
	});

	Engine.register_fn("log_error", |Message:&str| {
		eprintln!("[Rhai ERROR] {}", Message);
	});

	Engine.register_fn("log_warn", |Message:&str| {
		eprintln!("[Rhai WARN] {}", Message);
	});

	// Path manipulation.
	Engine.register_fn("path_join", |Base:&str, Suffix:&str| -> String {
		Path::new(Base).join(Suffix).to_string_lossy().to_string()
	});

	Engine.register_fn("path_exists", |Path:&str| -> bool {
		Path::new(Path).exists()
	});

	// String utilities.
	Engine.register_fn("to_uppercase", |Text:&str| -> String {
		Text.to_uppercase()
	});

	Engine.register_fn("to_lowercase", |Text:&str| -> String {
		Text.to_lowercase()
	});

	Engine
}

/// Push the script context into a Rhai scope.
fn CreateScope(Context:&Context::Struct) -> Scope<'_> {
	let mut Scope = Scope::new();

	Scope.push("profile_name", Context.ProfileName.clone());

	Scope.push("cwd", Context.Cwd.clone());

	Scope.push("manifest_dir", Context.ManifestDir.clone());

	Scope.push(
		"target_triple",
		Context.TargetTriple.clone().unwrap_or_default(),
	);

	Scope.push(
		"workbench_type",
		Context.WorkbenchType.clone().unwrap_or_default(),
	);

	let mut FeaturesMap = rhai::Map::new();

	for (Key, Value) in &Context.Features {
		FeaturesMap.insert(Key.into(), (*Value).into());
	}

	Scope.push("features", FeaturesMap);

	Scope
}

/// Extract environment variables from a Rhai dynamic value.
fn ExtractEnvironmentMap(Dynamic:Dynamic) -> HashMap<String, String> {
	let mut EnvironmentMap = HashMap::new();

	match Dynamic.try_cast::<rhai::Map>() {
		Some(Map) => {
			for (Key, Value) in Map {
				match Value.is_string() {
					true => {
						EnvironmentMap
							.insert(Key.to_string(), Value.to_string());
					},

					false => {
						match Value.is_int() {
							true => {
								EnvironmentMap.insert(
									Key.to_string(),
									Value.as_int().unwrap_or(0).to_string(),
								);
							},

							false => {
								match Value.is_bool() {
									true => {
										EnvironmentMap.insert(
											Key.to_string(),
											Value
												.as_bool()
												.unwrap_or(false)
												.to_string(),
										);
									},

									false => {
										EnvironmentMap.insert(
											Key.to_string(),
											Value.to_string(),
										);
									},
								}
							},
						}
					},
				}
			}
		},

		None => {},
	}

	EnvironmentMap
}

/// Extract feature flags from a Rhai dynamic value.
fn ExtractFeatureMap(Dynamic:Dynamic) -> HashMap<String, bool> {
	let mut FeatureMap = HashMap::new();

	match Dynamic.try_cast::<rhai::Map>() {
		Some(Map) => {
			for (Key, Value) in Map {
				match Value.is_bool() {
					true => {
						FeatureMap.insert(
							Key.to_string(),
							Value.as_bool().unwrap_or(false),
						);
					},

					false => {},
				}
			}
		},

		None => {},
	}

	FeatureMap
}

#[cfg(test)]
mod Tests {

	use super::*;

	#[test]
	fn test_create_engine() {
		let Engine = CreateEngine();

		assert!(Engine.compile("let x = 1;").is_ok());
	}

	#[test]
	fn test_engine_map_support() {
		let Engine = crate::Build::Rhai::Engine::Fn();

		let Result = Engine.eval::<rhai::Map>("let m = #{}; m[\"a\"] = 1; m");

		assert!(Result.is_ok(), "{:?}", Result.err());
	}

	#[test]
	fn test_extract_env_map() {
		let mut Map = rhai::Map::new();

		Map.insert("KEY1".into(), "value1".into());

		Map.insert("KEY2".into(), 42.into());

		Map.insert("KEY3".into(), true.into());

		let Value = Dynamic::from(Map);

		let Environment = ExtractEnvironmentMap(Value);

		assert_eq!(Environment.get("KEY1"), Some(&"value1".to_string()));

		assert_eq!(Environment.get("KEY2"), Some(&"42".to_string()));

		assert_eq!(Environment.get("KEY3"), Some(&"true".to_string()));
	}

	#[test]
	fn test_extract_feature_map() {
		let mut Map = rhai::Map::new();

		Map.insert("feature1".into(), true.into());

		Map.insert("feature2".into(), false.into());

		let Value = Dynamic::from(Map);

		let Features = ExtractFeatureMap(Value);

		assert_eq!(Features.get("feature1"), Some(&true));

		assert_eq!(Features.get("feature2"), Some(&false));
	}
}
