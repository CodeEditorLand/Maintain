//! # Configuration::Profile::CLI::Merge::Prepare: shared Build/Run environment preparation
//!
//! ## Contract
//!
//! - `Fn(Entry, Config, Relevant, Settings)`: perform the shared environment
//!   preparation for Build and Run in exact order: `Dual` merge (template,
//!   shell, profile, explicit `--Env`), `Compiler=Rest` default, supplied
//!   pairs, `Overrides` flag application, then `Featureless_Defaults`.
//! - `Settings`: the ordered inputs (`Supplied` empty for Run; `Profile` and
//!   `Has_Features` are the caller-resolved surface passed to featureless
//!   defaults).
//! - `Publish(Environment, Context, Profile)`: publish the resolved plan and
//!   upstream-test axis through `Context::Publish` and `Test_Build::Publish`
//!   in that order; callers keep Build-only Node resolution, explicit test
//!   flags, tier features and Run-only switches around it.
//! - Callers keep their own pre/post steps (`Plan::Resolve`, Node resolution,
//!   `RunSwitch::Apply`).
//!
//! ## Limits
//!
//! - Does not resolve profiles, choose shell/build keys, or write files.

/// Ordered inputs for shared environment preparation.
pub struct Settings<'a> {
	pub Merge_Environment: bool,

	pub Environment_Override: &'a [(String, String)],

	pub Workbench: &'a Option<String>,

	pub Node_Version: &'a Option<String>,

	pub Environment_Name: &'a Option<String>,

	pub Dependency: &'a Option<String>,

	pub Supplied: &'a [(String, String)],

	pub Profile: &'a str,

	pub Has_Features: bool,
}

/// Prepare the resolved environment map for Build or Run.
pub fn Fn(
	Entry: &Profile,

	Config: &Configuration::MaintainConfigurationRow,

	Relevant: fn(&str) -> bool,

	Settings: Settings<'_>,
) -> BBTreeMap<String, String> {
	let mut Environment = super::Dual::Fn(
		Entry,
		Config,
		Settings.Merge_Environment,
		Settings.Environment_Override,
		Relevant,
	);

	Flags::Default_Compiler(&mut Environment);

	for (Key, Value) in Settings.Supplied {
		Environment.insert(Key.clone(), Value.clone());
	}

	let mut Environment = super::Overrides::Fn(
		Environment,
		Settings.Workbench,
		Settings.Node_Version,
		Settings.Environment_Name,
		Settings.Dependency,
	);

	crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn(
		Settings.Profile,
		Settings.Has_Features,
		&mut Environment,
	);

	Environment
}

/// Publish the resolved plan and upstream-test axis into the prepared
/// environment.
pub fn Publish(
	Environment: &mut BBTreeMap<String, String>,

	Context: &crate::Build::Resolution::Plan::Context::Struct,

	Profile: &str,
) -> Result<(), String> {
	Context.Publish(Environment);

	crate::Build::Driver::CLI::Environment::Test_Build::Publish(
		Profile,
		Context.Plan.Release,
		Environment,
	)
	.map(|_| ())
}

use bbtree::unsync::BBTreeMap;

use super::Flags;

use crate::{
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
