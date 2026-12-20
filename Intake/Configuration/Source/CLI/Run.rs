//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to `Feature`; `None` is refused because every verb is explicit.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - Refuses a failed answer from `Feature::Line` or `Feature::Manifest`
//!   (mechanism: `Result<(), String>`).
//!
//! ## Limits
//!
//! - Has no dependencies; does not write a manifest or change an
//!   already-started Cargo build.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.

use crate::CLI::Verb::Enum;

/// Dispatch one parsed verb to `Feature`.
///
/// # Errors
///
/// Returns the cause when the verb is absent or the answer fails.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	match Verb {
		Some(Enum::Known) => {
			for Each in crate::Feature::Known() {
				println!("{}", Each);
			}

			Ok(())
		},

		Some(Enum::Line { Mechanism }) => {
			let Required:Vec<&str> =
				Mechanism.iter().map(|Each| Each.as_str()).collect();

			let Answer = crate::Feature::Line(&Required)?;

			println!("{}", Answer);

			Ok(())
		},

		Some(Enum::Manifest { Path, Mechanism }) => {
			let Required:Vec<&str> =
				Mechanism.iter().map(|Each| Each.as_str()).collect();

			let Path = Path.display().to_string();

			let Answer = crate::Feature::Manifest(&Required, &Path)?;

			println!("{}", Answer);

			Ok(())
		},

		None => {
			Err(String::from("Feature needs a verb: Known, Line or Manifest"))
		},
	}
}
