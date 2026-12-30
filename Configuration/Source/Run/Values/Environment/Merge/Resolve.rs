//! # Run::Values::Environment::Merge::Resolve: the four-layer merge
//!
//! ## Contract
//!
//! - `Fn(Profile:&Profile, MergeShell:bool, Overrides:&[(String, String)]) ->
//!   Type<BBTreeMap<String, String>>`: merge template defaults, then shell
//!   variables when `MergeShell` is true, then `Profile.Environment`, then
//!   `Overrides`, in that order.
//! - `MUST` let later layers overwrite earlier ones: overrides beat the
//!   profile, the profile beats the shell, and the shell beats the template
//!   defaults.
//! - `ShellVariables::Const`: the shell variable names the build system owns,
//!   read from `Common::Environment::Keys::Shell`; the build key vocabulary
//!   (`Common::Environment::Keys::Build`) and the workbench flags
//!   (`Workbench::Names::Const`) are merged with it, so the standalone run
//!   receives the same shell variables `Build` does.
//!
//! ## Limits
//!
//! - Never returns `Err`; the `Type` signature matches the other run steps.
//! - Does not validate the merged environment.
//! - Does not own the shell-key vocabulary; `Common::Environment::Keys` owns
//!   it.
//!
//! Implementation detail: `ApplyTemplateDefaults::Fn` and
//! `MergeShellEnvironment::Fn` are the two private layers `Fn` applies, and no
//! other definition calls them.

/// Merge the environment from the template, the shell, the profile and the
/// command line, in that order.
pub fn Fn(
	Profile:&Profile,

	MergeShell:bool,

	Overrides:&[(String, String)],
) -> Type<BBTreeMap<String, String>> {
	let mut Environment = BBTreeMap::new();

	ApplyTemplateDefaults::Fn(&mut Environment);

	match MergeShell {
		true => {
			MergeShellEnvironment::Fn(&mut Environment);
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

pub mod ApplyTemplateDefaults;

pub mod MergeShellEnvironment;

pub mod ShellVariables;

use bbtree::unsync::BBTreeMap;

use crate::Run::{
	Entry::Error::Result::Type,
	Setup::Profile::Model::Entry::Struct as Profile,
	Values::Fallback::Port::DefaultLiveReloadPort::Const as DefaultLiveReloadPort,
};
