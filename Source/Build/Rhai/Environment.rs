//! # Build::Rhai::Environment: merge the environment layers
//!
//! ## What this is
//!
//! Merges the template defaults, the profile variables, the workbench
//! variables, the feature flags, the script's output and the current process
//! environment into one map, lowest priority first.
//!
//! ## Why it exists
//!
//! A build's environment is assembled from five sources, and the order is
//! the contract: a profile overrides a template, a script overrides a
//! profile. One merge means two callers cannot layer them differently.
//!
//! ## What it refuses
//!
//! - A second order: the layers are applied in one sequence.
//! - A lost variable: a later layer overrides, never drops.
//! - A hidden expansion: `${NAME}` references are resolved once, last.
//!
//! Implementation detail: `ApplyPrefixes` and `ExpandVariables` are the two
//! finishing steps `Fn` performs, and no other definition calls them.

use std::collections::HashMap;

pub mod Apply;

pub mod Feature;

pub mod Format;

pub mod Merge;

pub mod Validate;

pub mod Workbench;

/// Merge every environment layer into one map.
pub fn Fn(
	TemplateEnvironment:HashMap<String, String>,

	ProfileEnvironment:HashMap<String, String>,

	WorkbenchEnvironment:HashMap<String, String>,

	FeatureEnvironment:HashMap<String, String>,

	ScriptEnvironment:HashMap<String, String>,

	PreserveCurrent:bool,
) -> HashMap<String, String> {
	let mut Resolved = HashMap::new();

	// Start with the current environment when it was asked for.
	match PreserveCurrent {
		true => {
			for (Key, Value) in std::env::vars_os() {
				match (Key.into_string(), Value.into_string()) {
					(Ok(KeyText), Ok(ValueText)) => {
						Resolved.insert(KeyText, ValueText);
					},

					_ => {},
				}
			}
		},

		false => {},
	}

	// Template values are the lowest priority.
	for (Key, Value) in TemplateEnvironment {
		Resolved.insert(Key, Value);
	}

	// Profile values override the template.
	for (Key, Value) in ProfileEnvironment {
		Resolved.insert(Key, Value);
	}

	// Workbench values override the profile.
	for (Key, Value) in WorkbenchEnvironment {
		Resolved.insert(Key, Value);
	}

	// Feature flags.
	for (Key, Value) in FeatureEnvironment {
		Resolved.insert(Key, Value);
	}

	// Script values are the highest priority.
	for (Key, Value) in ScriptEnvironment {
		Resolved.insert(Key, Value);
	}

	// Apply the per-crate variable prefixes.
	ApplyPrefixes(&mut Resolved);

	// Expand `${NAME}` references in the values.
	ExpandVariables(&mut Resolved);

	Resolved
}

/// Apply the environment variable prefix of each crate.
fn ApplyPrefixes(_EnvironmentVariables:&mut HashMap<String, String>) {
	// The known crate prefixes. This is a no-op today: the prefixes are
	// applied by the configuration, and a future pass could derive them.
	let Prefixes = [
		("air", "AIR_"),
		("cocoon", "MOUNTAIN_"),
		("grove", "VSCODE_"),
		("maintain", "LAND_"),
	];

	let _ = Prefixes;
}

/// Expand `${NAME}` references inside the values.
fn ExpandVariables(EnvironmentVariables:&mut HashMap<String, String>) {
	// Snapshot the values so a reference reads the pre-expansion state.
	let Original:HashMap<String, String> = EnvironmentVariables.clone();

	for Value in EnvironmentVariables.values_mut() {
		let mut Expanded = Value.clone();

		let mut Start = 0;

		while let Some(Open) = Expanded[Start..].find("${") {
			let AbsOpen = Start + Open;

			let Close = match Expanded[AbsOpen..].find('}') {
				Some(Found) => Found,

				None => {
					break;
				},
			};

			let VarName = Expanded[AbsOpen + 2..AbsOpen + Close].to_string();

			match Original.get(&VarName) {
				Some(Replacement) => {
					Expanded.replace_range(
						AbsOpen..AbsOpen + Close + 1,
						Replacement,
					);

					// Continue from after the replacement.
					Start = AbsOpen + Replacement.len();
				},

				None => {
					// Not a known variable: skip past the reference.
					Start = AbsOpen + Close + 1;
				},
			}
		}

		*Value = Expanded;
	}
}
