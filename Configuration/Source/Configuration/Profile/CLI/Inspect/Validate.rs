//! # Configuration::Profile::CLI::Inspect::Validate: Validate one profile's configuration.
//!
//! ## Contract
//!
//! - `From_Plan(&Plan::Context, Config, Indent, Check_Workbench) -> Type<()>`:
//!   validate the declared details of the profile the canonical plan resolved.
//!   The plan owns alias, route, feature and generated-artifact resolution and
//!   refusal; this leaf only reports the declared entry's warnings and issues.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.
//! - Does not resolve a profile; `Build::Resolution::Plan::Resolve::Fn` owns that.

/// Validate one resolved profile's configuration.
pub fn From_Plan(
	Context: &crate::Build::Resolution::Plan::Context::Struct,

	Config: &Configuration::MaintainConfigurationRow,

	Indent: &str,

	Check_Workbench: bool,
) -> ErrorResultType<()> {
	let Entry = &Context.Entry;

	println!(
		"\nValidating Profile:: {}",
		Context.Plan.Profile.as_str().green()
	);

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
use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Configuration;
