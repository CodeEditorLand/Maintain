//! # Configuration::Profile::CLI::Present::List: List every profile the configuration declares.
//!
//! ## Contract
//!
//! - `Fn`: List every profile the configuration declares.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Present`; the parent module owns
//!   the shared contract.

/// List every profile the configuration declares.
pub fn Fn(
	Title:&str,

	Config:&Configuration::MaintainConfigurationRow,

	Verbose:bool,

	Indent:&str,

	Verbose_Indent:&str,

	Bundlers:bool,
) -> ErrorResultType<()> {

	println!("\n{Title}");

	println!("{}\n", "=".repeat(50));

	// Group the profiles by kind.
	let mut DebugProfiles:Vec<_> = Config
		.Profiles
		.iter()
		.filter(|(Key, _)| crate::Configuration::Profile::Kind::Is_Debug(Key))
		.collect();

	let mut ReleaseProfiles:Vec<_> = Config
		.Profiles
		.iter()
		.filter(|(Key, _)| {
			crate::Configuration::Profile::Kind::Is_Production(Key)

				|| Key.starts_with("web")
		})
		.collect();

	let mut BundlerProfiles:Vec<_> = match Bundlers {
		true => {
			Config
				.Profiles
				.iter()
				.filter(|(Key, _)| {
					Key.contains("bundler")

						|| Key.contains("swc")

						|| Key.contains("oxc")
				})
				.collect()
		},

		false => Vec::new(),
	};

	DebugProfiles.sort_by_key(|(Key, _)| Key.as_str());

	ReleaseProfiles.sort_by_key(|(Key, _)| Key.as_str());

	BundlerProfiles.sort_by_key(|(Key, _)| Key.as_str());

	// Print the debug profiles.
	println!("{}:", "Debug Profiles".yellow());

	println!();

	for (Name, Entry) in &DebugProfiles {
		let Marker = match Config
			.CLI
			.as_ref()
			.and_then(|Settings| Settings.DefaultProfile.as_ref())
			.map(|Text| Text.as_str())
			.unwrap_or("")

			== Name.as_str()

		{
			true => " [RECOMMENDED]",

			false => "",
		};

		println!(
			"{Indent}{:<20} - {}{}",

			Name.green(),

			Entry.Description.as_deref().unwrap_or("No description"),

			Marker.bright_magenta()
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("{Verbose_Indent}Workbench: {}", Workbench);
				},

				None => {},
			}

			match &Entry.Features {
				Some(Features) => {
					for (Feature, Enabled) in Features {
						println!(
							"{Verbose_Indent}{:>20} {} = {}",

							Feature.cyan(),

							(match *Enabled {
								true => "[X]",

								false => "[ ]",
							}),

							Enabled
						);
					}
				},

				None => {},
			}
		}
	}

	// Print the release profiles.
	println!("\nRelease Profiles:");

	for (Name, Entry) in &ReleaseProfiles {
		println!(
			"{Indent}{:<20} - {}",

			Name.green(),

			Entry.Description.as_deref().unwrap_or("No description")
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("{Verbose_Indent}Workbench: {}", Workbench);
				},

				None => {},
			}
		}
	}

	// Print the bundler profiles.
	match BundlerProfiles.is_empty() {
		true => {},

		false => {
			println!("\nBundler Profiles:");

			for (Name, Entry) in &BundlerProfiles {
				println!(
					"{Indent}{:<20} - {}",

					Name.green(),

					Entry.Description.as_deref().unwrap_or("No description")
				);
			}
		},
	}

	// Print the CLI aliases, when the file declares any.
	match &Config.CLI {
		Some(CLIConfig) => {
			match CLIConfig.ProfileAliases.is_empty() {
				true => {},

				false => {
					println!("\nProfile Aliases:");

					for (AliasName, Target) in &CLIConfig.ProfileAliases {
						println!(
							"{Indent}{:<10} -> {}",

							AliasName.cyan(),

							Target
						);
					}
				},
			}
		},

		None => {},
	}

	println!();

	Ok(())
}

use colored::Colorize;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
