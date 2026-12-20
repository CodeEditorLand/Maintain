//! # Format::Markdown: normalise the tables of a Markdown file
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Outcome::Struct>`: read the file, run
//!   `Hosted::Markdown::Format::Fn` on its text, and write it back through
//!   `Hosted::File::Write_Changed` only when the bytes changed.
//! - `MUST NOT` re-implement table formatting; `Hosted::Markdown::Format` owns
//!   the rule so generators can call it at emission (mechanism:
//!   `Hosted::Markdown::Format::Fn`).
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

use std::fs;

use crate::{
	Format::{Outcome, Target},
	Runtime::Error::Result::Type,
};

/// Normalise every table of one Markdown file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(Target:&Target::Struct) -> Type<Outcome::Struct> {

	let Bytes = fs::read(&Target.Path)?;

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Text) => Text,

		Err(_) => return Ok(Done(Target, false, true)),
	};

	let Normalised = Hosted::Markdown::Format::Fn(Text);

	if Normalised == Text {
		return Ok(Done(Target, false, false));
	}

	Hosted::File::Write_Changed(&Target.Path, &Normalised).map_err(|Why| {
		crate::Runtime::Error::Enum::IO(std::io::Error::other(Why))
	})?;

	Ok(Done(Target, true, false))
}

/// The outcome of one file.
fn Done(Target:&Target::Struct, Changed:bool, Skipped:bool) -> Outcome::Struct {

	Outcome::Struct {
		Changed,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped,
	}
}
