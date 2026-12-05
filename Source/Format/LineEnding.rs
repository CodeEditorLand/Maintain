
//! # Format::LineEnding: normalise a text file's endings and last newline
//!
//! ## What this is
//!
//! The byte rule: every line of a text file ends with `\n`, and the last
//! line ends with one too.
//!
//! ## Why it exists
//!
//! One rule in this repository is not a language and needs no program:
//! every text file ends its lines with `\n` and ends its last line with
//! one. The root `.editorconfig` states it once for the whole tree -
//! `end_of_line = lf`, `insert_final_newline = true` - and this pass is
//! that rule, written where the tree can be reformatted without a package
//! manager present.
//!
//! The `[*.rs]` section unsets both keys, because `rustfmt` owns Rust
//! whitespace. That is an editor instruction, not a fence: the ported
//! line-ending step never consulted the file it converted, and a Rust file
//! that arrives with a carriage return still has to lose it before
//! `rustfmt` reads it.
//!
//! ## What it refuses
//!
//! - A seam call: this is a byte rule over a file the pass already opened,
//!   so it never spawns a program and never depends on one being installed.
//! - A binary file: the first eight kilobytes are inspected for a null
//!   byte, which is the test the ported tool applied, so an image or an
//!   archive is skipped and reported rather than rewritten.
//! - A byte-order mark: the pass rewrites line endings only, so a file that
//!   opens with one keeps it. Stripping it is a separate decision and not
//!   this rule.
//! - A write that changes nothing: a file already ending its lines with
//!   `\n` is left untouched, so a run over a clean tree touches no inode.
//!
//! Implementation detail: `Span`, `Skipped`, `Binary` and `Normalise` are
//! the rule's own, used only by `Fn`.

use std::fs;

use crate::Format::{Outcome, Target};
use crate::Runtime::Error::Result::Type;

/// How many leading bytes are inspected before a file is called binary.
const Span:usize = 8000;

/// Normalise one text file's line endings and final newline.
pub fn Fn(Target:&Target::Struct) -> Type<Outcome::Struct> {
	let Bytes = fs::read(&Target.Path)?;

	if Binary(&Bytes) {
		return Ok(Skipped(Target));
	}

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Text) => Text,

		Err(_) => return Ok(Skipped(Target)),
	};

	let Normalised = Normalise(Text);

	if Normalised == Text {
		return Ok(Outcome::Struct {
			Path: Target.Path.clone(),
			Kind: Target.Kind,
			Changed: false,
			Skipped: false,
		});
	}

	fs::write(&Target.Path, Normalised.as_bytes())?;

	Ok(Outcome::Struct {
		Path: Target.Path.clone(),
		Kind: Target.Kind,
		Changed: true,
		Skipped: false,
	})
}

/// The outcome of a file this pass will not rewrite.
fn Skipped(Target:&Target::Struct) -> Outcome::Struct {
	Outcome::Struct {
		Path: Target.Path.clone(),
		Kind: Target.Kind,
		Changed: false,
		Skipped: true,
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
