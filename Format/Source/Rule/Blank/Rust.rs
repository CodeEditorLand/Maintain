//! # Format::Rule::Blank::Rust: the blank-line rule for Rust source
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Outcome::FormatOutcomeRow>`: apply the
//!   blank-line rule to one Rust file; return `Changed`, `Unchanged` or
//!   `Skipped`.
//! - `Transform(Source:&str) -> String`: the source with a blank line after
//!   every boundary that earns one.
//! - `MUST` leave a line inside a multi-line string, a raw string, a character
//!   literal or a block comment as written (mechanism: `Mid::ScanMid`,
//!   `Scan::String`, `Scan::Block`).
//! - `MUST` skip a path under a `Runtime::Walk::Skip::Directory::Fn` directory,
//!   a file that is not UTF-8 and a file the walk cannot read (mechanism:
//!   `Keep::Fn`, `std::str::from_utf8`, `match`).
//! - `MUST` write the file only when `Transform::Fn` changed the text
//!   (mechanism: `Done == Text`).
//! - `MUST` fence attribute lists, `use` blocks, macro brace bodies, module
//!   openers and comment lines so none of them earns a blank line, and `MUST`
//!   treat a `local` preamble as a statement ending in `;` so the blank after
//!   it separates the header from its shapes (mechanism: `Attribute`, `Use`,
//!   `Macro`, `Module`, `Local`, `Comment`, `Insert`).
//!
//! ## Limits
//!
//! - Scans line by line; a string, raw string or block comment spanning lines
//!   is tracked through `Mid::ScanMid`, including the nesting depth of Rust
//!   block comments, so only the `*/` matching the outermost `/*` closes the
//!   comment.
//! - Does not decide whether the file is generated; `Tree` asks `Generated`
//!   before a target reaches this pass.
//!
//! Implementation detail: `OpenBraceMaxDepth::Const`, `Mid::ScanMid`,
//! `Read::Fn`, `Keep::Fn`, `Attribute`, `Use`, `Local`, `Macro`, `Module`,
//! `Comment`, `Changed`, `Unchanged` and `Skipped` are the module's own, used
//! only by `Fn` and `Transform::Fn`.

mod Support;

pub mod Transform;

/// Apply the blank-line rule to one Rust file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Outcome::FormatOutcomeRow> {
	if !crate::Rule::Blank::Rust::Support::Rule::Keep::Fn(&Target.Path) {
		return Ok(Outcome::FormatOutcomeRow::Skipped(Target));
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Bytes),
		Text,
		_,
		return Ok(Outcome::FormatOutcomeRow::Skipped(Target))
	));

	let Done = crate::Rule::Blank::Rust::Transform::Fn(Text);

	if Done == Text {
		return Ok(Outcome::FormatOutcomeRow::Unchanged(Target));
	}

	crate::Integrity::Guard::Fn(&Target.Path, Text, &Done)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	crate::Write::Fn(&Target.Path, Done.as_bytes())?;

	Ok(Outcome::FormatOutcomeRow::Changed(Target))
}

use std::fs;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
