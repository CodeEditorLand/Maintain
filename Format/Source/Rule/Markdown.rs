//! # Format::Rule::Markdown: normalise the tables of a Markdown file
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Outcome::FormatOutcomeRow>`: read the
//!   file, run `Hosted::Markdown::Table::Format::Fn` on its text, and write it
//!   back through `Hosted::File::Writes::WriteChanged::Fn` only when the bytes changed.
//! - `MUST NOT` re-implement table formatting;
//!   `Hosted::Markdown::Table::Format::Fn` owns the rule so generators can call
//!   it at emission (mechanism: `Hosted::Markdown::Table::Format::Fn`).
//! - Refuses a file that is not UTF-8 by reporting it skipped (mechanism:
//!   `from_utf8`, `Done`).
//!
//! ## Limits
//!
//! - Does not touch prose outside a table; the rule owns that limit.
//! - Does not decide which files are Markdown; `Tree`/`Dispatch` own that.
//!
//! Because: the formatter and the generator call the same function, so a
//! generated Markdown file is already normalised and this pass reports it
//! unchanged.

/// Normalise every table of one Markdown file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Outcome::FormatOutcomeRow> {
	let Bytes = fs::read(&Target.Path)?;

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Text) => Text,

		Err(_) => return Ok(Outcome::FormatOutcomeRow::Skipped(Target)),
	};

	let Normalised = Hosted::Markdown::Table::Format::Fn(Text);

	if Normalised == Text {
		return Ok(Outcome::FormatOutcomeRow::Unchanged(Target));
	}

	crate::Integrity::Guard::Fn(&Target.Path, Text, &Normalised)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	Hosted::File::Writes::WriteChanged::Fn(&Target.Path, &Normalised).map_err(
		|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::IO(
				std::io::Error::other(Why),
			)
		},
	)?;

	Ok(Outcome::FormatOutcomeRow::Changed(Target))
}

use std::fs;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
