//! # Format::Context::Generated: the files that declare themselves generated
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> bool`: whether the file's head carries a line that says
//!   `generated` and says `do not edit` or `do not modify`, in any comment
//!   syntax.
//! - `MUST` read at most the first 8192 bytes (`Head::Const`) of the file
//!   (mechanism: one `read` into a `Buffer` of `Head::Const` bytes).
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
//! Implementation detail: `Head::Const`, `Refusals::Const`, `Generated::Const`
//! and `Says::Fn` are the steps of one read, used only by `Fn`.
//!
//! Because: a generated file's bytes are a digest a gate compares, so the file
//! itself is asked rather than a path list that goes stale when a generator
//! writes somewhere new.

mod Head;

mod Refusals;

mod Generated;

mod Says;

/// Whether `At` declares itself generated, in its own head.
pub fn Fn(At:&Path) -> bool {
	if !At.is_file() {
		return false;
	}

	let mut Buffer =
		[0u8; crate::Format::Context::Generated::Head::Const as usize];

	let mut Handle = M!(Take_Ok_Or(File::open(At), Handle, _, return false));

	let Read = M!(Take_Ok_Or(Handle.read(&mut Buffer), Read, _, return false));

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Buffer[..Read]),
		Text,
		_,
		return false
	));

	crate::Format::Context::Generated::Says::Fn(Text)
}

use std::{fs::File, io::Read, path::Path};
