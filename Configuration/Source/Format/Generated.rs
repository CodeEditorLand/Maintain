//! # Format::Generated: the files that declare themselves generated
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> bool`: whether the file's head carries a line that says
//!   `generated` and says `do not edit` or `do not modify`, in any comment
//!   syntax.
//! - `MUST` read at most the first 8192 bytes (`Head`) of the file (mechanism:
//!   one `read` into a `Buffer` of `Head` bytes).
//! - `MUST` compare the head case-insensitively (mechanism:
//!   `to_ascii_lowercase`).
//! - Refuses a non-file path, an unreadable file and a head that is not UTF-8
//!   by returning `false` (mechanism: `is_file`, `match`).
//!
//! ## Limits
//!
//! - Does not claim a file whose stamp lies past the first 8192 bytes.
//! - Does not report why a file could not be read; other fences report an
//!   unreadable file.
//! - Does not recognise a stamp that uses neither refusal phrase.
//!
//! Implementation detail: `Head`, `Refusals`, `Generated` and `Says` are the
//! steps of one read, used only by `Fn`.
//!
//! Because: a generated file's bytes are a digest a gate compares, so the file
//! itself is asked rather than a path list that goes stale when a generator
//! writes somewhere new.

use std::{fs::File, io::Read, path::Path};

/// How much of a file's head is read before it is treated as hand-written.
///
/// The generated Surface tiles and the fenced Markdown assets carry a
/// documented contract header before their stamp, which pushes the line past
/// 512 bytes (around 900 in the longest current tile); 8192 leaves room for a
/// longer header without turning the fence into a read of every file it
/// judges.
const Head:u64 = 8192;

/// The two spellings of the refusal a generated file carries.
///
/// `do not edit` is what both generators here write; `do not modify` is the
/// same instruction from a tool that is not in this tree, and a stamp that
/// says it is as much a refusal as the other.
const Refusals:[&str; 2] = ["do not edit", "do not modify"];

/// The word that makes a line a claim of generation rather than a mention.
const Generated:&str = "generated";

/// Whether `At` declares itself generated, in its own head.
pub fn Fn(At:&Path) -> bool {
	if !At.is_file() {
		return false;
	}

	let mut Buffer = [0u8; Head as usize];

	let mut Handle = M!(Take_Ok_Or(File::open(At), Handle, _, return false));

	let Read = M!(Take_Ok_Or(Handle.read(&mut Buffer), Read, _, return false));

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Buffer[..Read]),
		Text,
		_,
		return false
	));

	Says(Text)
}

/// Whether the head `Text` carries a generator's stamp.
fn Says(Text:&str) -> bool {
	for Line in Text.lines() {
		let Line = Line.to_ascii_lowercase();

		let Claim = Line.contains(Generated)
			&& Refusals.iter().any(|Each| Line.contains(Each));

		match Claim {
			true => return true,

			false => {},
		}
	}

	false
}
