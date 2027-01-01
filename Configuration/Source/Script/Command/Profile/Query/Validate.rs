//! # Script::Command::Profile::Query::Validate: Validate one build profile.

/// Validate one build profile.
pub(crate) fn Fn(LandRoot: &Path, Name: Option<&str>) -> ErrorResultType<()> {
	let Name = M!(Take_Some_Or(Name, Name, {
		return Err(RuntimeErrorEnum::Refused(
			"profile name required for validate".to_string(),
		));
	}));

	let Config = crate::Script::Command::Profile::Source::Load::Fn(LandRoot)?;

	crate::Script::Command::Profile::Tables::Header::Fn(&format!(
		"Validating Profile: {}",
		Name
	));

	if !Config.Profiles.contains_key(Name) {
		let mut Known: Vec<&String> = Config.Profiles.keys().collect();

		Known.sort();

		println!("Profile '{}' is not recognized", Name);

		println!();

		println!(
			"Known profiles: {}",
			Known
				.iter()
				.map(|Each| Each.as_str())
				.collect::<Vec<_>>()
				.join(" ")
		);

		return Err(RuntimeErrorEnum::Refused(format!(
			"unknown profile: {}",
			Name
		)));
	}

	println!("Profile '{}' is valid", Name);

	println!();

	crate::Script::Command::Profile::Query::Show::Fn(LandRoot, Some(Name))
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
