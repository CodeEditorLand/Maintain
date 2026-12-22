//! # Run::Environment::Resolve: the four-layer merge
//!
//! ## Contract
//!
//! - `Fn(Profile:&Profile, MergeShell:bool, Overrides:&[(String, String)]) ->
//!   Type<HashMap<String, String>>`: merge template defaults, then shell
//!   variables when `MergeShell` is true, then `Profile.Environment`, then
//!   `Overrides`, in that order.
//! - `MUST` let later layers overwrite earlier ones: overrides beat the
//!   profile, the profile beats the shell, and the shell beats the template
//!   defaults.
//! - `ShellVariables`: the shell variable names the build system owns, read
//!   from `Common::Environment::Keys::Shell`; the build key vocabulary
//!   (`Common::Environment::Keys::Build`) and the workbench flags
//!   (`Workbench::Names`) are merged with it, so the standalone run receives
//!   the same shell variables `Build` does.
//!
//! ## Limits
//!
//! - Never returns `Err`; the `Type` signature matches the other run steps.
//! - Does not validate the merged environment.
//! - Does not own the shell-key vocabulary; `Common::Environment::Keys` owns
//!   it.
//!
//! Implementation detail: `ApplyTemplateDefaults` and `MergeShellEnvironment`
//! are the two private layers `Fn` applies, and no other definition calls them.

use std::collections::HashMap;

use crate::Run::{
	Error::Result::Type,
	Fallback::DefaultLiveReloadPort::Const as DefaultLiveReloadPort,
	Profile::Entry::Struct as Profile,
};

/// Merge the environment from the template, the shell, the profile and the
/// command line, in that order.
pub fn Fn(
	Profile:&Profile,

	MergeShell:bool,

	Overrides:&[(String, String)],
) -> Type<HashMap<String, String>> {
	let mut Environment = HashMap::new();

	ApplyTemplateDefaults(&mut Environment);

	match MergeShell {
		true => {
			MergeShellEnvironment(&mut Environment);
		},

		false => {},
	}

	match &Profile.Environment {
		Some(ProfileEnvironment) => {
			for (Key, Value) in ProfileEnvironment {
				Environment.insert(Key.clone(), Value.clone());
			}
		},

		None => {},
	}

	for (Key, Value) in Overrides {
		Environment.insert(Key.clone(), Value.clone());
	}

	Ok(Environment)
}

/// Populate the template defaults, the lowest-priority layer.
fn ApplyTemplateDefaults(Environment:&mut HashMap<String, String>) {
	Environment.entry("NODE_VERSION".to_string()).or_insert("22".to_string());

	Environment
		.entry("NODE_OPTIONS".to_string())
		.or_insert("--max-old-space-size=16384".to_string());

	Environment.entry("HOT_RELOAD".to_string()).or_insert("true".to_string());

	Environment.entry("WATCH".to_string()).or_insert("true".to_string());

	Environment
		.entry("LIVE_RELOAD_PORT".to_string())
		.or_insert(DefaultLiveReloadPort.to_string());

	Environment.entry("Level".to_string()).or_insert("silent".to_string());

	Environment.entry("RUST_LOG".to_string()).or_insert("info".to_string());
}

/// The shell variables the build system owns, read by every run-side
/// consumer from this one list; the workbench flags come from the workbench
/// registry.
pub const ShellVariables:&[&str] = Common::Environment::Keys::Shell;

/// Merge the shell variables the build system owns, the second layer.
fn MergeShellEnvironment(Environment:&mut HashMap<String, String>) {
	for Variable in ShellVariables
		.iter()
		.copied()
		.chain(Common::Environment::Keys::Build.iter().copied())
		.chain(super::Workbench::Names.iter().copied())
	{
		match std::env::var(Variable) {
			Ok(Value) => {
				Environment.insert(Variable.to_string(), Value);
			},

			Err(_Cause) => {},
		}
	}
}
