//! # Format::LineEnding: normalise a text file's endings and last newline
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Outcome::Struct>`: replace `\r\n` with
//!   `\n` and append a final `\n` when missing, writing the file only when the
//!   text changed.
//! - `MUST` inspect at most the first 8000 bytes for a null byte and skip a
//!   file that has one (mechanism: `Binary`, `Span`).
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
//! Implementation detail: `Span`, `Skipped`, `Binary` and `Normalise` are the
//! rule's own, used only by `Fn`.

use std::fs;

use crate::{
	Format::{Outcome, Target},
	Runtime::Error::Result::Type,
};

/// How many leading bytes are inspected before a file is called binary.
const Span:usize = 8000;

/// Normalise one text file's line endings and final newline.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(Target:&Target::Struct) -> Type<Outcome::Struct> {

	let Bytes = fs::read(&Target.Path)?;

	if Binary(&Bytes) {
		return Ok(Skipped(Target));
	}

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Bytes),

		Text,

		_,

		return Ok(Skipped(Target))
	));

	let Normalised = Normalise(Text);

	if Normalised == Text {
		return Ok(Outcome::Struct {
			Changed:false,
			Kind:Target.Kind,
			Path:Target.Path.clone(),
			Skipped:false,
		});
	}

	fs::write(&Target.Path, Normalised.as_bytes())?;

	Ok(Outcome::Struct {
		Changed:true,
		Kind:Target.Kind,
		Path:Target.Path.clone(),
		Skipped:false,
	})
}

/// The outcome of a file this pass will not rewrite.
fn Skipped(Target:&Target::Struct) -> Outcome::Struct {

	Outcome::Struct {
		Changed:false,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped:true,
	}
}

/// Whether the bytes are a file this pass will not read as text.
fn Binary(Bytes:&[u8]) -> bool {

	let Head = &Bytes[..Bytes.len().min(Span)];

	Head.contains(&0)
}

/// The text with its lines and its last line ended by `\n`.
fn Normalise(Text:&str) -> String {

	let Converted = Text.replace("\r\n", "\n");

	if Converted.is_empty() || Converted.ends_with('\n') {
		return Converted;
	}

	let mut Done = Converted;

	Done.push('\n');

	Done
}
