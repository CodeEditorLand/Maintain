//! # Configuration::Profile::CLI::Inspect::Resolve: Show the environment resolution of one profile.
//!
//! ## Contract
//!
//! - `From_Plan(&Plan::Context, Indent, Route) -> Type<()>`: render the profile
//!   resolution in the default `Table` format.
//! - `With_Format_From_Plan(&Plan::Context, Indent, Route, Format) ->
//!   Type<()>`: honour every `ConfigurationCore::Output::Format::OutputFormat`:
//!   `Table` keeps the human report, `JSON` prints one JSON object, and
//!   `Environment` prints sorted `KEY='VALUE'` shell assignments.
//! - `Model::From_Plan` owns the format-neutral data; this module only renders
//!   it.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.
//! - Reports the profile entry the canonical plan resolved; it does not merge
//!   templates, the shell or CLI overrides.
//! - Does not resolve a profile; `Build::Resolution::Plan::Resolve::Fn` owns that.

pub mod Environment;

pub mod JSON;

pub mod Model;

/// Show the environment resolution of one resolved profile in the default
/// table format.
pub fn From_Plan(
	Context: &crate::Build::Resolution::Plan::Context::Struct,

	Indent: &str,

	Route: bool,
) -> ErrorResultType<()> {
	let Data = Model::From_Plan(Context, Route);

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

/// Show one resolved profile resolution in the requested output format.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the JSON document cannot be serialized.
pub fn With_Format_From_Plan(
	Context: &crate::Build::Resolution::Plan::Context::Struct,

	Indent: &str,

	Route: bool,

	Format: &::ConfigurationCore::Output::Format::OutputFormat,
) -> ErrorResultType<()> {
	match Format {
		::ConfigurationCore::Output::Format::OutputFormat::Table => {
			From_Plan(Context, Indent, Route)
		},

		::ConfigurationCore::Output::Format::OutputFormat::JSON => {
			let Data = Model::From_Plan(Context, Route);

			let Text = JSON::Fn(&Data).map_err(RuntimeErrorEnum::Manifest)?;

			println!("{Text}");

			Ok(())
		},

		::ConfigurationCore::Output::Format::OutputFormat::Environment => {
			print!("{}", Environment::Fn(&Model::From_Plan(Context, Route)));

			Ok(())
		},
	}
}

use colored::Colorize;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
