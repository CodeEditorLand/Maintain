//! # Run::Setup::CLI::Launch::Run: Run one profile.
//!
//! ## Contract
//!
//! - `Fn(Argument, Name, Config, DryRun, HotReload) -> Type<()>`: run the
//!   profile the canonical `Build::Resolution::Plan::Resolve` context resolved.
//!   The plan owns alias, generated-route, feature, Decision, icon, output-path
//!   and artifact validation; this leaf only layers the run-only environment
//!   (shell merge, explicit flags, test axis, hot-reload/watch switches) and
//!   launches the development child.
//!
//! ## Limits
//!
//! - Does not resolve a profile independently; a missing route, feature or
//!   generated artifact is refused by `Build::Resolution::Plan::Resolve`.

/// Run one profile through the canonical plan.
pub(crate) fn Fn(
	Argument:&Struct,

	Name:&str,

	Config:&Configuration::Struct,

	DryRun:bool,

	HotReload:bool,
) -> Type<()> {
	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	// The same explicit override pairs `Maintain Build` hands the canonical
	// resolver, so a conflicting `--Env` or flag is refused by the one plan
	// instead of silently diverging from the build.
	let mut Plan_Overrides = Argument.EnvironmentOverride.clone();

	if let Some(Value) = &Argument.Environment {
		Plan_Overrides.push((String::from("NODE_ENV"), Value.clone()));
	}

	if let Some(Value) = &Argument.NodeVersion {
		Plan_Overrides.push((String::from("NODE_VERSION"), Value.clone()));
	}

	if let Some(Value) = &Argument.Dependency {
		Plan_Overrides.push((String::from("Dependency"), Value.clone()));
	}

	if let Some(Value) = &Argument.Workbench {
		Plan_Overrides.push((Value.clone(), String::from("true")));
	}

	// `Build::Resolution::Plan` is the one resolver: it follows the profile
	// alias, selects the `-reactor` variation, resolves the Route row, the
	// Decision row, the canonical features, Air features, icon and output
	// paths, and validates the generated artifacts and manual overrides.
	let Context = crate::Build::Resolution::Plan::Resolve(
		&LandRoot,
		Name,
		&Plan_Overrides,
		&[],
		Config,
	)?;

	let Resolved = Context.Plan.Profile.clone();

	let Entry = &Context.Entry;

	// Print the run header.
	crate::Configuration::Profile::CLI::Present::Header::Fn(
		"Run", &Resolved, Entry,
	);

	// Resolve the environment with the dual-path merge, keeping the run-only
	// shell vocabulary and `--MergeEnv` switch.
	let mut EnvironmentVariables =
		crate::Configuration::Profile::CLI::Merge::Dual::Fn(
			Entry,
			Config,
			Argument.MergeEnvironment,
			&Argument.EnvironmentOverride,
			crate::Run::Setup::CLI::Resolve::Relevant::Fn,
		);

	// The compiler every profile uses unless a later layer says otherwise, as
	// in `Build`: a profile, a template or `--Env Compiler=...` still wins.
	EnvironmentVariables
		.entry("Compiler".to_string())
		.or_insert_with(|| "Rest".to_string());

	// Apply the explicit flag overrides.
	let mut EnvironmentVariables =
		crate::Configuration::Profile::CLI::Merge::Overrides::Fn(
			EnvironmentVariables,
			&Argument.Workbench,
			&Argument.NodeVersion,
			&Argument.Environment,
			&Argument.Dependency,
		);

	// Route-only profiles (and configured profiles without a feature set) have
	// no profile environment of their own. Give them the same build defaults
	// `Build` supplies, without overriding a profile, template or CLI value.
	crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn(
		&Resolved,
		Entry.Features.is_some(),
		&mut EnvironmentVariables,
	);

	// Publish the canonical Route row, LandBundle* Decision row, Cargo
	// features, icon key and Air features from the resolved plan, so the dev
	// child and Sky receive the same route environment the build does.
	Context.Publish(&mut EnvironmentVariables);

	// Publish the explicit test-build axis as `Build` does, so the dev child
	// and the frontend cache see the normalized gate/selection and production
	// profiles cannot start with ambient test staging.
	crate::Build::Driver::CLI::Environment::Test_Build::Publish(
		&Resolved,
		Context.Plan.Release,
		&mut EnvironmentVariables,
	)
	.map_err(Enum::Refused)?;

	// The run-only switches are explicit CLI flags, so they are the last word
	// on the three variables the development server reads; without this the
	// parsed `--HotReload`, `--Watch` and `--LiveReloadPort` values never
	// reach the child.
	crate::Run::Values::Environment::Switch::Apply::Fn(
		&mut EnvironmentVariables,
		HotReload,
		Argument.Watch,
		Argument.LiveReloadPort,
	);

	// Print the resolved configuration.
	if Argument.Verbose || DryRun {
		crate::Configuration::Profile::CLI::Present::Print::Fn(
			&EnvironmentVariables,
			" ",
		);
	}

	// A dry run stops here.
	match DryRun {
		true => {
			println!("\nDry run complete. No changes made.");

			return Ok(());
		},

		false => {},
	}

	// Execute the run.
	crate::Run::Setup::CLI::Launch::Execute::Fn(
		&Resolved,
		Config,
		&EnvironmentVariables,
		&Argument.RunArgs,
	)
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	CLI::Run::Contract::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::Command::Stream,
};
