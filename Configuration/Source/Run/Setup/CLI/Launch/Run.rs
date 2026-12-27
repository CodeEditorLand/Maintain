//! # Run::Setup::CLI::Launch::Run: Run one profile.

/// Run one profile.
pub(crate) fn Fn(
	Argument:&Struct,

	Name:&str,

	Config:&Configuration::Struct,

	DryRun:bool,

	HotReload:bool,
) -> Type<()> {
	// Resolve the profile name, following an alias when the file has one.
	let Resolved =
		crate::Configuration::Profile::CLI::Merge::Alias::Fn(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found. Available profiles: {}",
			Resolved,
			Config.Profiles.keys().cloned().collect::<Vec<_>>().join(", ")
		)));
	}));

	// Print the run header.
	crate::Configuration::Profile::CLI::Present::Header::Fn(
		"Run", &Resolved, Entry,
	);

	// Resolve the environment with the dual-path merge.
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

	// The Route record is authoritative for the route keys, as in `Build`:
	// `TauriConfigOverride` selects the host from `LandPreset`/`Variant`/
	// `Product`/`TierSchemeAssets`, so the dev child must receive the same
	// route environment the build does.
	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	let Route = crate::Build::Resolution::Route::Profile::For_Profile::Fn(
		&LandRoot, &Resolved,
	)?;

	if let Some(Row) = &Route {
		for (Key, Value) in
			crate::Build::Resolution::Route::Output::Env_Pairs::Fn(Row)
		{
			EnvironmentVariables.insert(Key.to_string(), Value);
		}
	}

	// Route-only profiles (and configured profiles without a feature set) have
	// no profile environment of their own. Give them the same build defaults
	// `Build` supplies, without overriding a profile, template or CLI value.
	crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn(
		&Resolved,
		Entry.Features.is_some(),
		&mut EnvironmentVariables,
	);

	// Generated route profiles publish the same descriptor-derived Cargo
	// features and icon key `Maintain Build` uses, so the dev child forwards
	// the route gates and renders the same icon without re-deriving them.
	if let Some(Descriptor) =
		crate::Build::Resolution::Profile_Descriptor::Find(&Resolved)
	{
		crate::Build::Resolution::Profile_Descriptor::Apply(
			Descriptor,
			&mut EnvironmentVariables,
		);
	}

	// Resolve the one Rest–Sky plan row after the Route environment is merged,
	// then publish its LandBundle* pairs for the dev child and Sky, as `Build`
	// does.
	let Decision = crate::Build::Contract::Decision::Resolve::Fn(
		&Resolved,
		Route.as_ref(),
		&EnvironmentVariables,
	)?;

	for (Key, Value) in
		crate::Build::Contract::Decision::Env_Pairs::Fn(&Decision)
	{
		EnvironmentVariables.insert(Key.to_string(), Value);
	}

	// Publish the explicit test-build axis as `Build` does, so the dev child
	// and the frontend cache see the normalized gate/selection and production
	// profiles cannot start with ambient test staging.
	crate::Build::Driver::CLI::Environment::Test_Build::Publish(
		&Resolved,
		Decision.Release,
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

use crate::{
	CLI::Run::Contract::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};
