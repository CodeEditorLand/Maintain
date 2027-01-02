//! # Format::Rule::Blank::TypeScript: the blank-line rule for TypeScript source
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Option<Outcome::FormatOutcomeRow>>`:
//!   apply the blank-line rule to one file; `Ok(None)` when the extension is
//!   not `ts`, `tsx`, `js` or `jsx`.
//! - `MUST` delegate the text transform to
//!   `Style::Blank::TypeScript::Transform::Fn` so `dum Format` and the emitters
//!   share one rule.
//! - `MUST` skip a path under a `Runtime::Walk::Skip::Directory::Fn` directory,
//!   a stem passing `Skip::GeneratedStem`, and a file that is not UTF-8
//!   (mechanism: `Owned::Fn`, `Keep::Fn`, `std::str::from_utf8`).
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

mod Owned;

mod Keep;

/// Apply the blank-line rule to one file Prettier owns.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Option<Outcome::FormatOutcomeRow>> {
	if !crate::Rule::Blank::TypeScript::Owned::Fn(&Target.Path) {
		return Ok(None);
	}

	if !crate::Rule::Blank::TypeScript::Keep::Fn(&Target.Path) {
		return Ok(Some(Outcome::FormatOutcomeRow::Skipped(Target)));
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Bytes),
		Text,
		_,
		return Ok(Some(Outcome::FormatOutcomeRow::Skipped(Target)))
	));

	let Done = Style::Blank::TypeScript::Transform::Fn(Text);

	if Done == Text {
		return Ok(Some(Outcome::FormatOutcomeRow::Unchanged(Target)));
	}

	crate::Integrity::Guard::Fn(&Target.Path, Text, &Done)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	crate::Write::Fn(&Target.Path, Done.as_bytes())?;

	Ok(Some(Outcome::FormatOutcomeRow::Changed(Target)))
}

use std::fs;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
