//! # Configuration::Profile::CLI::Inspect::Resolve: Show the environment resolution of one profile.
//!
//! ## Contract
//!
//! - `Fn`: Show the environment resolution of one profile.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.

/// Show the environment resolution of one profile.
pub fn Fn(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Route:bool,
) -> Type<()> {

	let Resolved =
		crate::Configuration::Profile::CLI::Merge::Alias::Fn(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found.",

			Resolved
		)));
	}));

	println!("\nResolved Profile:: {}", Resolved.green());

	println!("{}\n", "=".repeat(50));

	// The Route/Variant row from the single Route record, when the profile
	// maps.
	if Route {
		match crate::Runtime::Root::Fn::Fn().ok().and_then(|LandRoot| {
			crate::Build::Resolution::Route::Profile::For_Profile::Fn(
				&LandRoot, &Resolved,
			)
			.ok()
			.flatten()
		}) {
			Some(Row) => {
				println!(
					"Route: {}\n",

					crate::Build::Resolution::Route::Output::Summary::Fn(&Row)
				)
			},

			None => {},
		}
	}

	// Profile information.
	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		},

		None => {},
	}

	match &Entry.Workbench {
		Some(Workbench) => {
			println!("Workbench: {}", Workbench);
		},

		None => {},
	}

	// Environment variables.
	match &Entry.Environment {
		Some(Environment) => {
			println!("\nEnvironment Variables ({}):", Environment.len());

			for (Key, Value) in Environment {
				println!("{Indent}{} = {}", Key.green(), Value);
			}
		},

		None => {},
	}

	// Features.
	match &Entry.Features {
		Some(Features) => {
			println!("\nFeatures ({}):", Features.len());

			for (Feature, Enabled) in Features {
				println!(
					"{Indent}{} {}",

					(match *Enabled {
						true => "[X]",

						false => "[ ]",
					}),

					Feature
				);
			}
		},

		None => {},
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
