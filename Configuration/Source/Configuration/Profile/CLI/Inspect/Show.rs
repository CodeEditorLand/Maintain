//! # Configuration::Profile::CLI::Inspect::Show: Show the details of one profile.
//!
//! ## Contract
//!
//! - `Fn`: Show the details of one profile.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.

/// Show the details of one profile.
pub fn Fn(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Workbench_Details:bool,

	Build_Command:bool,
) -> Type<()> {

	let Resolved =
		crate::Configuration::Profile::CLI::Merge::Alias::Fn(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found.",

			Resolved
		)));
	}));

	println!("\nProfile:: {}", Resolved.green());

	println!("{}\n", "=".repeat(50));

	// Description.
	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		},

		None => {},
	}

	// Workbench.
	match &Entry.Workbench {
		Some(Workbench) => {
			println!("\nWorkbench:");

			println!("{Indent}Type: {}", Workbench);

			if Workbench_Details {
				match &Config.Workbench {
					Some(WorkbenchConfig) => {
						match &WorkbenchConfig.Features {
							Some(Features) => {
								match Features.get(Workbench) {
									Some(Found) => {
										crate::Configuration::Profile::CLI::Present::Print_Workbench::Fn(Found);
									},

									None => {},
								}
							},

							None => {},
						}
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Environment variables.
	println!("\nEnvironment Variables:");

	match &Entry.Environment {
		Some(Environment) => {
			let mut SortedEnvironment:Vec<_> = Environment.iter().collect();

			SortedEnvironment.sort_by_key(|(Key, _)| Key.as_str());

			for (Key, Value) in SortedEnvironment {
				println!("{Indent}{:<25} = {}", Key, Value);
			}
		},

		None => {},
	}

	// Features.
	match &Entry.Features {
		Some(Features) => {
			println!("\nFeatures:");

			println!("\n{Indent}Enabled:");

			let mut SortedFeatures:Vec<_> =
				Features.iter().filter(|(_, Enabled)| **Enabled).collect();

			SortedFeatures.sort_by_key(|(Key, _)| Key.as_str());

			for (Feature, _) in &SortedFeatures {
				println!("{Indent}{:<30}", Feature.green());
			}
		},

		None => {},
	}

	// Build command.
	if Build_Command {
		println!(
			"\nBuild Command: {}",

			crate::Configuration::Profile::CLI::Inspect::Command::Fn(
				&Resolved, Config
			)
		);
	}

	println!();

	Ok(())
}

use colored::Colorize;

use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::Error::{Enum, Result::Type},
};
