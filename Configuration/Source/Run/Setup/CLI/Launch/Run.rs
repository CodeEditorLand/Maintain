//! # Run::Setup::CLI::Launch::Run: Run one profile.
//!
//! ## Contract
//!
//! - `Fn(Argument, Name, Config, DryRun, HotReload) -> Type<()>`: run the
//!   profile the canonical `Build::Resolution::Plan::Resolve::Fn` context resolved.
//!   The plan owns alias, generated-route, feature, Decision, icon, output-path
//!   and artifact validation; this leaf only layers the run-only environment
//!   (shell merge, explicit flags, test axis, hot-reload/watch switches) and
//!   launches the development child.
//!
//! ## Limits
//!
//! - Does not resolve a profile independently; a missing route, feature or
//!   generated artifact is refused by `Build::Resolution::Plan::Resolve::Fn`.

/// Run one profile through the canonical plan.
pub(crate) fn Fn(
	Argument: &ContractArgumentRow,

	Name: &str,

	Config: &Configuration::MaintainConfigurationRow,

	DryRun: bool,

	HotReload: bool,
) -> ErrorResultType<()> {
	let LandRoot = ::Runtime::Root::Fn::Fn()?;

	// The same explicit override pairs `Maintain Build` hands the canonical
	// resolver, so a conflicting `--Env` or flag is refused by the one plan
	// instead of silently diverging from the build.
	let Plan_Overrides = crate::Configuration::Profile::CLI::Merge::Flags::Plan_Pairs(
		&Argument.EnvironmentOverride,
		&Argument.Workbench,
		&Argument.NodeVersion,
		&Argument.Environment,
		&Argument.Dependency,
	);

	// `Build::Resolution::Plan` is the one resolver: it follows the profile
	// alias, selects the `-reactor` variation, resolves the Route row, the
	// Decision row, the canonical features, Air features, icon and output
	// paths, and validates the generated artifacts and manual overrides.
	let Context = crate::Build::Resolution::Plan::Resolve::Fn(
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
		crate::Configuration::Profile::CLI::Merge::Prepare::Fn(
			Entry,
			Config,
			crate::Run::Setup::CLI::Resolve::Relevant::Fn,
			crate::Configuration::Profile::CLI::Merge::Prepare::Settings {
				Merge_Environment: Argument.MergeEnvironment,
				Environment_Override: &Argument.EnvironmentOverride,
				Workbench: &Argument.Workbench,
				Node_Version: &Argument.NodeVersion,
				Environment_Name: &Argument.Environment,
				Dependency: &Argument.Dependency,
				Supplied: &[],
				Profile: &Resolved,
				Has_Features: Entry.Features.is_some(),
			},
		);

	// Publish the canonical Route row, LandBundle* Decision row, Cargo
	// features, icon key and Air features from the resolved plan and normalize
	// the explicit test-build axis, so the dev child and Sky receive the same
	// route environment the build does.
	crate::Configuration::Profile::CLI::Merge::Prepare::Publish(
		&mut EnvironmentVariables,
		&Context,
		&Resolved,
	)
	.map_err(RuntimeErrorEnum::Refused)?;

	// The run-only switches are explicit CLI flags, so they are the last word
	// on the three variables the development server reads; without this the
	// parsed `--HotReload`, `--Watch` and `--LiveReloadPort` values never
	// reach the child.
	::RunSwitch::Apply::Fn(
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

use colored::Colorize;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{
	CLI::Run::Contract::Argument::ContractArgumentRow,
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
