//! # Format::Rule::LineEnding: normalise a text file's endings and last newline
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Outcome::Struct>`: replace `\r\n` with
//!   `\n` and append a final `\n` when missing, writing the file only when the
//!   text changed.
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
pub fn Fn(Target:&Target::Struct) -> Type<Outcome::Struct> {
	let Bytes = fs::read(&Target.Path)?;

	if crate::Format::Rule::LineEnding::Binary::Fn(&Bytes) {
		return Ok(Outcome::Struct::Skipped(Target));
	}

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Bytes),
		Text,
		_,
		return Ok(Outcome::Struct::Skipped(Target))
	));

	let Normalised = Style::LineEnding::Normalise(Text);

	if Normalised == Text {
		return Ok(Outcome::Struct::Unchanged(Target));
	}

	crate::Format::Write::Fn(&Target.Path, Normalised.as_bytes())?;

	Ok(Outcome::Struct::Changed(Target))
}

use std::fs;

use ::Generator::Runtime::Error::Result::Type;

use crate::Format::{Outcome, Target};
