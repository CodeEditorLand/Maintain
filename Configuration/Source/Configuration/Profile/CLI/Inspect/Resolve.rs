//! # Configuration::Profile::CLI::Inspect::Resolve: Show the environment resolution of one profile.
//!
//! ## Contract
//!
//! - `Fn(Name, Config, Indent, Route) -> Type<()>`: render the profile
//!   resolution in the default `Table` format.
//! - `With_Format(Name, Config, Indent, Route, Format) -> Type<()>`: honour
//!   every `Configuration::Output::Format::Enum`: `Table` keeps the human
//!   report, `JSON` prints one JSON object, and `Environment` prints sorted
//!   `KEY='VALUE'` shell assignments.
//! - `Model::Fn` owns the format-neutral data; this module only renders it.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.
//! - Reports the profile as the configuration file declares it; it does not
//!   merge templates, the shell or CLI overrides.

pub mod Environment;

pub mod JSON;

pub mod Model;

/// Show the environment resolution of one profile in the default table format.
///
/// # Errors
///
/// Returns `Enum::Refused` when the profile is not declared in `Config`.
pub fn Fn(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Route:bool,
) -> Type<()> {
	let Data = Model::Fn(Name, Config, Route)?;

	println!("\nResolved Profile:: {}", Data.Name.green());

	println!("{}\n", "=".repeat(50));

	match &Data.Route {
		Some(Route) => {
			println!("Route: {Route}\n");
		},

		None => {},
	}

	match &Data.Description {
		Some(Description) => {
			println!("Description: {Description}");
		},

		None => {},
	}

	match &Data.Workbench {
		Some(Workbench) => {
			println!("Workbench: {Workbench}");
		},

		None => {},
	}

	if Data.Environment_Declared {
		println!("\nEnvironment Variables ({}):", Data.Environment.len());

		for (Key, Value) in &Data.Environment {
			println!("{Indent}{} = {}", Key.green(), Value);
		}
	}

	if Data.Features_Declared {
		println!("\nFeatures ({}):", Data.Features.len());

		for (Feature, Enabled) in &Data.Features {
			println!(
				"{Indent}{} {Feature}",
				(match *Enabled {
					true => "[X]",

					false => "[ ]",
				})
			);
		}
	}

	println!();

	Ok(())
}

/// Show one profile resolution in the requested output format.
///
/// # Errors
///
/// Returns `Enum::Refused` when the profile is not declared in `Config`, and
/// `Enum::Manifest` when the JSON document cannot be serialized.
pub fn With_Format(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Route:bool,

	Format:&crate::Configuration::Output::Format::Enum,
) -> Type<()> {
	match Format {
		crate::Configuration::Output::Format::Enum::Table => {
			Fn(Name, Config, Indent, Route)
		},

		crate::Configuration::Output::Format::Enum::JSON => {
			let Data = Model::Fn(Name, Config, Route)?;

			let Text = JSON::Fn(&Data).map_err(Enum::Manifest)?;

			println!("{Text}");

			Ok(())
		},

		crate::Configuration::Output::Format::Enum::Environment => {
			let Data = Model::Fn(Name, Config, Route)?;

			print!("{}", Environment::Fn(&Data));

			Ok(())
		},
	}
}

use colored::Colorize;

use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::Error::{Enum, Result::Type},
};
