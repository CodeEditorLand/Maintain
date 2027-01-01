//! # Script::Command::Profile::Query::Show: Show one build profile.

/// Show one build profile.
pub(crate) fn Fn(LandRoot: &Path, Name: Option<&str>) -> ErrorResultType<()> {
	let Name = M!(Take_Some_Or(Name, Name, {
		return Err(RuntimeErrorEnum::Refused(
			"profile name required for show".to_string(),
		));
	}));

	let Config = crate::Script::Command::Profile::Source::Load::Fn(LandRoot)?;

	let Entry = M!(Let_Some(Config.Profiles.get(Name), Entry, {
		return Err(RuntimeErrorEnum::Refused(format!(
			"unknown profile: {Name}"
		)));
	}));

	crate::Script::Command::Profile::Tables::Header::Fn(&format!(
		"Profile: {}",
		Name
	));

	println!("Description: {}", Entry.Description.as_deref().unwrap_or("-"));

	println!("Workbench: {}", Entry.Workbench.as_deref().unwrap_or("-"));

	println!();

	println!("Environment Variables:");

	match &Entry.Environment {
		Some(Environment) => {
			let mut Keys: Vec<&String> = Environment.keys().collect();

			Keys.sort();

			for Key in Keys {
				println!("  {}={}", Key, Environment[Key]);
			}
		},

		None => {},
	}

	println!();

	println!("Features:");

	match &Entry.Features {
		Some(Features) => {
			let mut Keys: Vec<&String> = Features.keys().collect();

			Keys.sort();

			for Key in Keys {
				println!("  {}: {}", Key, Features[Key]);
			}
		},

		None => {},
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
