//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to `Feature`; `None` is refused because every verb is explicit.
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm
//!   (mechanism: exhaustive `match`).
//! - Refuses a failed answer from `Feature::Line` or `Feature::Manifest`
//!   (mechanism: `Result<(), String>`).
//!
//! ## Limits
//!
//! - Has no dependencies; does not write a manifest or change an
//!   already-started Cargo build.
//!
//! Because: an exhaustive `match` over `CLI::Verb::CLIVerbEnum` means a new
//! verb cannot be parsed and then silently ignored.

/// Dispatch one parsed verb to `Feature`.
///
/// # Errors
///
/// Returns the cause when the verb is absent or the answer fails.
pub fn Fn(Verb: Option<CLIVerbEnum>) -> Result<(), String> {
	match Verb {
		Some(CLIVerbEnum::Known) => {
			for Each in crate::Feature::Contract::Known::Fn() {
				println!("{}", Each);
			}

			Ok(())
		},

		Some(CLIVerbEnum::Line { Mechanism }) => {
			let Required: Vec<&str> =
				Mechanism.iter().map(|Each| Each.as_str()).collect();

			println!("{}", crate::Feature::Contract::Line::Fn(&Required)?);

			Ok(())
		},

		Some(CLIVerbEnum::Manifest { Path, Mechanism }) => {
			let Required: Vec<&str> =
				Mechanism.iter().map(|Each| Each.as_str()).collect();

			println!(
				"{}",
				crate::Feature::Contract::Manifest::Fn(
					&Required,
					&Path.display().to_string()
				)?
			);

			Ok(())
		},

		None => {
			Err(String::from("Feature needs a verb: Known, Line or Manifest"))
		},
	}
}

use crate::CLI::Verb::CLIVerbEnum;
