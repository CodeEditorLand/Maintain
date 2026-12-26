//! # Configuration::Profile::CLI::Inspect::Validate: Validate one profile's configuration.
//!
//! ## Contract
//!
//! - `Fn`: Validate one profile's configuration.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.

/// Validate one profile's configuration.
pub fn Fn(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Check_Workbench:bool,
) -> Type<()> {

	let Resolved =
		crate::Configuration::Profile::CLI::Merge::Alias::Fn(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found.",

			Resolved
		)));
	}));

	println!("\nValidating Profile:: {}", Resolved.green());

	println!("{}\n", "=".repeat(50));

	let mut Issues = Vec::new();

	let mut Warnings = Vec::new();

	// Description.
	match Entry.Description.is_none() {
		true => {
			Warnings.push("Profile has no description".to_string());
		},

		false => {},
	}

	// Workbench.
	match &Entry.Workbench {
		Some(Workbench) => {
			if Check_Workbench {
				match &Config.Workbench {
					Some(WorkbenchConfig) => {
						match &WorkbenchConfig.Available {
							Some(Available) => {
								match !Available.contains(Workbench) {
									true => {
										Issues.push(format!(
											concat!(
												"Workbench '{}' not ",

												"defined in workbench ",

												"configuration"
											),

											Workbench
										));
									},

									false => {},
								}
							},

							None => {},
						}
					},

					None => {},
				}
			}
		},

		None => {
			Issues.push("Profile has no workbench type specified".to_string());
		},
	}

	// Environment variables.
	match Entry.Environment.as_ref().is_none_or(|Each| Each.is_empty()) {
		true => {
			Warnings.push(
				"Profile has no environment variables defined".to_string(),
			);
		},

		false => {},
	}

	// Display the result.
	match Issues.is_empty() && Warnings.is_empty() {
		true => {
			println!("{}", "Profile is valid!".green());
		},

		false => {
			match Warnings.is_empty() {
				true => {},

				false => {
					println!(
						"\n{} Warnings:",

						Warnings.len().to_string().yellow()
					);

					for Warning in &Warnings {
						println!("{Indent}- {}", Warning.yellow());
					}
				},
			}

			match Issues.is_empty() {
				true => {},

				false => {
					println!("\n{} Issues:", Issues.len().to_string().red());

					for Issue in &Issues {
						println!("{Indent}- {}", Issue.red());
					}
				},
			}
		},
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
