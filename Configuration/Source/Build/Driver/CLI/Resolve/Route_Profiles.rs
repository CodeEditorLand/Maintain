//! # Build::Driver::CLI::Resolve::Route_Profiles: list the route profiles the single Route record declares and the configuration does not name (`debug-server`, `production-server`, ...)

/// List the route profiles the single Route record declares and the
/// configuration does not name (`debug-server`, `production-server`, ...).
pub(crate) fn Fn(
	Config: &Configuration::MaintainConfigurationRow,
) -> ErrorResultType<()> {
	let LandRoot = ::Runtime::Root::Fn::Fn()?;

	let Rows =
		crate::Build::Resolution::Route::Profile::All_Profiles::Fn(&LandRoot)?;

	let Extra: Vec<_> = Rows
		.iter()
		.filter(|Each| !Config.Profiles.contains_key(&Each.Profile))
		.collect();

	let Generated: Vec<_> = crate::Build::Resolution::Profile_Descriptor::All()
		.iter()
		.filter(|Each| {
			Each.Reactor
				&& !Config.Profiles.contains_key(Each.Name)
				&& !Rows.iter().any(|Row| Row.Profile.as_str() == Each.Name)
		})
		.collect();

	if Extra.is_empty() && Generated.is_empty() {
		return Ok(());
	}

	if !Extra.is_empty() {
		println!(
			"\nRoute Profiles (single Route record, not in {}):",
			crate::Configuration::Load::Config_File
		);

		println!();

		for Row in Extra {
			println!(
				"  {:<24} - preset {} (route {}, variant {})",
				Row.Profile, Row.Preset, Row.LandRoute, Row.Variant
			);
		}
	}

	if !Generated.is_empty() {
		println!(
			"\nGenerated Reactor Variations (not in {}):",
			crate::Configuration::Load::Config_File
		);

		println!();

		for Each in Generated {
			println!(
				"  {:<32} - base {} (preset {}, icon {})",
				Each.Name, Each.Base, Each.Preset, Each.Icon
			);
		}
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	Build::Driver::CLI::Resolve::Build::Fn as Build,
	CLI::Build::Argument::BuildArgumentRow,
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
use self::Fn as Route_Profiles;
