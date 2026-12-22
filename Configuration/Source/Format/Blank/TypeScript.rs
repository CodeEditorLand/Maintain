//! # Format::Blank::TypeScript: the blank-line rule for TypeScript source
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Option<Outcome::Struct>>`: apply the
//!   blank-line rule to one file; `Ok(None)` when the extension is not `ts`,
//!   `tsx`, `js` or `jsx`.
//! - `MUST` delegate the text transform to
//!   `Style::Blank::TypeScript::Transform` so `dum Format` and the emitters
//!   share one rule.
//! - `MUST` skip a path under a `Runtime::Walk::Skip::Directory` directory, a
//!   stem passing `Skip::GeneratedStem`, and a file that is not UTF-8
//!   (mechanism: `Owned`, `Keep`, `std::str::from_utf8`).
//! - `MUST` write the file only when `Transform` changed the text (mechanism:
//!   `Done == Text`).
//!
//! ## Limits
//!
//! - Applies to `.ts`, `.tsx`, `.js` and `.jsx` only; JSON, CSS and the other
//!   Prettier extensions are not this rule's to insert.
//!
//! Because: the blank-line rule belongs to the canonical style, so this
//! module owns only the file boundary.

use std::{
	fs,
	path::{Component, Path},
};

use crate::{
	Format::{Outcome, Target},
	Runtime::Error::Result::Type,
};

/// Apply the blank-line rule to one file Prettier owns.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(Target:&Target::Struct) -> Type<Option<Outcome::Struct>> {

	if !Owned(&Target.Path) {
		return Ok(None);
	}

	if !Keep(&Target.Path) {
		return Ok(Some(Outcome::Struct::Skipped(Target)));
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Bytes),

		Text,

		_,

		return Ok(Some(Outcome::Struct::Skipped(Target)))
	));

	let Done = Style::Blank::TypeScript::Transform(Text);

	if Done == Text {
		return Ok(Some(Outcome::Struct::Unchanged(Target)));
	}

	fs::write(&Target.Path, Done.as_bytes())?;

	Ok(Some(Outcome::Struct::Changed(Target)))
}

/// Whether the blank-line rule applies to `At`.
fn Owned(At:&Path) -> bool {

	match (At).extension().and_then(|Each| Each.to_str()) {
		Some("ts") | Some("tsx") | Some("js") | Some("jsx") => true,

		_ => false,
	}
}

/// Whether the pass may rewrite `At`.
fn Keep(At:&Path) -> bool {

	for Each in At.components() {
		match Each {
			Component::Normal(Name) => {
				if crate::Runtime::Walk::Skip::Directory(
					&Name.to_string_lossy(),
				) {
					return false;
				}
			},

			_ => {},
		}
	}

	let Stem = M!(Take_Some_Or(
		At.file_stem().and_then(|Each| Each.to_str()),

		Stem,

		return false
	));

	if crate::Runtime::Walk::Skip::GeneratedStem(&Stem) {
		return false;
	}

	true
}
