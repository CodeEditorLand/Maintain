//! # Build::Driver::CLI::Resolve::VariantBuild: Build one shell variant through the single-name resolution path.

/// Build one shell variant through the single-name resolution path.
pub(crate) fn Fn(Argument:&BuildArgumentRow, Config:&Configuration::MaintainConfigurationRow) -> ErrorResultType<()> {

	let LandRoot = ::Runtime::Root::Fn::Fn()?;

	let Shell = match crate::Build::Resolution::Variant::Resolution::Resolve::Fn(
		&LandRoot,

		Some(
			Argument
				.Variant
				.as_deref()
				.or(Argument.Flavor.as_deref())
				.unwrap_or("Mountain"),
		),

		Argument.Flavor.as_deref(),

		Argument.Profile.as_deref(),
	) {
		Ok(Resolution) => Resolution,

		Err(RuntimeErrorEnum::Refused(Cause)) => {
			return Err(RuntimeErrorEnum::Refused(Cause));
		},

		Err(Cause) => return Err(Cause),
	};

	let ProfileName = Argument.Profile.clone().unwrap_or_else(|| {
		crate::Build::Resolution::Variant::Resolution::Default_Profile::Fn(
			&Shell.Variant,
		)
	});

	crate::Build::Resolution::Variant::Resolution::Print::Fn(&Shell);

	if Argument.DryRun {
		println!("\nDry run complete. No changes made.");

		return Ok(());
	}

	let mut Effective = Argument.clone();

	Effective.Profile = Some(ProfileName.clone());

	// The resolved variant shell environment is supplied beside the canonical
	// plan (it may extend the composed Cargo/Air features); the plan remains
	// the one resolver and the explicit `--Env` pairs stay validated overrides.
	let Supplied:Vec<(String, String)> = Shell
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	crate::Build::Driver::CLI::Resolve::Build::With_Supplied_Environment(
		&Effective,

		&ProfileName,

		Config,

		false,

		&Supplied,
	)
}

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::{
	Build::Driver::CLI::{
		Resolve::{
			Build::Fn as Build,
		},
	},
	CLI::Build::{
		Argument::BuildArgumentRow,
	},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};

use self::Fn as VariantBuild;
