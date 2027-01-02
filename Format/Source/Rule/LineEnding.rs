//! # Format::Rule::LineEnding: normalise a text file's endings and last newline
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Outcome::FormatOutcomeRow>`: replace
//!   `\r\n` with `\n` and append a final `\n` when missing, writing the file
//!   only when the text changed.
//! - `MUST` inspect at most the first 8000 bytes for a null byte and skip a
//!   file that has one (mechanism: `Binary::Fn`, `Span::Const`).
//! - `MUST` skip a file that is not UTF-8 (mechanism: `std::str::from_utf8`).
//! - `MUST` leave a file already ending its lines with `\n` untouched
//!   (mechanism: `Normalised == Text`).
//!
//! ## Limits
//!
//! - Does not strip a byte-order mark; the file keeps it.
//! - Does not convert a lone `\r`; only the `\r\n` pair is replaced.
//! - Spawns no program and does not depend on one being installed.
//!
//! Implementation detail: `Span::Const`, `Skipped` and `Binary::Fn` are the
//! rule's own; the text normaliser is `Style::LineEnding::Normalise`.

mod Span;

mod Binary;

/// Normalise one text file's line endings and final newline.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Outcome::FormatOutcomeRow> {
	let Bytes = fs::read(&Target.Path)?;

	if crate::Rule::LineEnding::Binary::Fn(&Bytes) {
		return Ok(Outcome::FormatOutcomeRow::Skipped(Target));
	}

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Bytes),
		Text,
		_,
		return Ok(Outcome::FormatOutcomeRow::Skipped(Target))
	));

	let Normalised = Style::LineEnding::Normalise(Text);

	if Normalised == Text {
		return Ok(Outcome::FormatOutcomeRow::Unchanged(Target));
	}

	crate::Integrity::Guard::Fn(&Target.Path, Text, &Normalised)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	crate::Write::Fn(&Target.Path, Normalised.as_bytes())?;

	Ok(Outcome::FormatOutcomeRow::Changed(Target))
}

use std::fs;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
