
//! # Run::Environment::Resolve: the four-layer merge
//!
//! ## What this is
//!
//! The one merge of a run's environment: the template defaults, then the
//! shell variables the build system owns, then the profile's own values,
//! then the command-line overrides.
//!
//! ## Why it exists
//!
//! The order is the contract: a profile value beats a shell value, and a
//! `KEY=VALUE` on the command line beats both. Stating the four layers in
//! one function is what makes that order reviewable.
//!
//! ## What it refuses
//!
//! - A second order: the layers are applied here and nowhere else.
//! - A renamed variable: the shell filter names the shipped literals.
//! - A silent override: the last layer is the caller's own list.
//!
//! Implementation detail: `ApplyTemplateDefaults` and `MergeShellEnv` are
//! the two private layers `Fn` applies, and no other definition calls them.

use std::collections::HashMap;

use crate::Run::Error::Result::Type;
use crate::Run::Fallback::DefaultLiveReloadPort::Const as DefaultLiveReloadPort;
use crate::Run::Profile::Entry::Struct as Profile;

/// Merge the environment from the template, the shell, the profile and the
/// command line, in that order.
pub fn Fn(
	Profile:&Profile,
	MergeShell:bool,
	Overrides:&[(String, String)],
) -> Type<HashMap<String, String>> {
	let mut Env = HashMap::new();

	ApplyTemplateDefaults(&mut Env);

	match MergeShell {
		true => {
			MergeShellEnv(&mut Env);
		}

		false => {}
	}

	match &Profile.Env {
		Some(ProfileEnvironment) => {
			for (Key, Value) in ProfileEnvironment {
				Env.insert(Key.clone(), Value.clone());
			}
		}

		None => {}
	}

	for (Key, Value) in Overrides {
		Env.insert(Key.clone(), Value.clone());
	}

	Ok(Env)
}

/// Populate the template defaults, the lowest-priority layer.
fn ApplyTemplateDefaults(Env:&mut HashMap<String, String>) {
	Env.entry("NODE_VERSION".to_string())
		.or_insert("22".to_string());

	Env.entry("NODE_OPTIONS".to_string())
		.or_insert("--max-old-space-size=16384".to_string());

	Env.entry("HOT_RELOAD".to_string())
		.or_insert("true".to_string());

	Env.entry("WATCH".to_string()).or_insert("true".to_string());

	Env.entry("LIVE_RELOAD_PORT".to_string())
		.or_insert(DefaultLiveReloadPort.to_string());

	Env.entry("Level".to_string())
		.or_insert("silent".to_string());

	Env.entry("RUST_LOG".to_string())
		.or_insert("info".to_string());
}

/// Merge the shell variables the build system owns, the second layer.
fn MergeShellEnv(Env:&mut HashMap<String, String>) {
	let RelevantVars = [
		"Browser",
		"Bundle",
		"Clean",
		"Compile",
		"Debug",
		"Dependency",
		"Mountain",
		"Wind",
		"Electron",
		"BrowserProxy",
		"NODE_ENV",
		"NODE_VERSION",
		"NODE_OPTIONS",
		"RUST_LOG",
		"AIR_LOG_JSON",
		"AIR_LOG_FILE",
		"Level",
		"HOT_RELOAD",
		"WATCH",
		"LIVE_RELOAD_PORT",
	];

	for Variable in RelevantVars {
		match std::env::var(Variable) {
			Ok(Value) => {
				Env.insert(Variable.to_string(), Value);
			}

			Err(_Cause) => {}
		}
	}
}
