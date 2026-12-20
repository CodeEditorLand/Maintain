//! # Manifest::NPM::Write: serialise the document back to disk
//!
//! ## Contract
//!
//! - `Fn(File) -> Type<bool>`: serialise `File.Data` with tab indentation and
//!   one trailing newline; write only when it differs from `File.Text`,
//!   returning whether it changed.
//! - `MUST` render with tab indentation and a trailing newline.
//! - Refuses a serialisation, UTF-8 or write failure as `Enum::Manifest`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not preserve original key order beyond what serde emits, and does not
//!   create parent directories.
//!
//! Because: a JSON rewrite is a whole-file rewrite, so the comparison against
//! `File.Text` is the only guard against churn.
//!
//! Implementation detail: `Render` is used by `Fn` alone.

use std::fs;

use serde::Serialize;

use crate::{
	Manifest::NPM::File,
	Runtime::Error::{Enum, Result::Type},
};

/// Write the file back, and report whether the text changed.
///
/// # Errors
///
/// Returns `Enum::Manifest` when serialisation, UTF-8 conversion or writing
/// the file fails.
pub fn Fn(File:&File::Struct) -> Type<bool> {

	let Next = Render(&File.Data)?;

	if Next == File.Text {
		return Ok(false);
	}

	fs::write(&File.Path, Next).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", File.Path.display(), Cause))
	})?;

	Ok(true)
}

/// Serialise a document with tab indentation and one trailing newline.
fn Render(Data:&serde_json::Value) -> Type<String> {

	let mut Out:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Out, Formatter);

	Data.serialize(&mut Writer)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	let mut Text = String::from_utf8(Out)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	Text.push('\n');

	Ok(Text)
}
