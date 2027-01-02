//! # Configuration::Profile::CLI::Inspect::Show: Show the details of one profile.
//!
//! ## Contract
//!
//! - `From_Plan(&Plan::Context, Config, Indent, Workbench_Details,
//!   Build_Command) -> Type<()>`: show the declared details of the profile the
//!   canonical plan resolved. The plan owns alias, route, feature and
//!   validation resolution; this leaf only renders `Context.Entry` and
//!   `Context.Plan`.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.
//! - Does not resolve a profile; `Build::Resolution::Plan::Resolve::Fn` owns that.

/// Show the details of one resolved profile.
pub fn From_Plan(
	Context: &crate::Build::Resolution::Plan::Context::Struct,

	Config: &Configuration::MaintainConfigurationRow,

	Indent: &str,

	Workbench_Details: bool,

	Build_Command: bool,
) -> ErrorResultType<()> {
	let Entry = &Context.Entry;

	println!("\nProfile:: {}", Context.Plan.Profile.as_str().green());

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
			let mut SortedEnvironment: Vec<_> = Environment.iter().collect();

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

			let mut SortedFeatures: Vec<_> =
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
				&Context.Plan.Base,
				Config
			)
		);
	}

	println!();

	Ok(())
}

use colored::Colorize;
use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Configuration;
