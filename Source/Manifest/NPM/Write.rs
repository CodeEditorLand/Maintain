
//! # Manifest::NPM::Write: serialise the document back to disk
//!
//! ## What this is
//!
//! The one write of a `package.json`: serialise the parsed document with
//! tab indentation and a trailing newline, and touch the file only when the
//! text differs from what was read.
//!
//! ## Why it exists
//!
//! A JSON rewrite is a whole-file rewrite, so the only protection against
//! needless churn is the comparison. Keeping the renderer beside the write
//! means one place decides the indentation the repository already uses.
//!
//! ## What it refuses
//!
//! - A blind write: identical text is not written, and the answer says so.
//! - A swallowed failure: a serialisation or write error is a manifest
//!   error, never a silent success.
//! - A different indentation: the tab is the form this tree emits, and no
//!   caller may choose another.
//!
//! Implementation detail: `Render` is used by `Fn` alone.

use std::fs;

use serde::Serialize;

use crate::Manifest::NPMFile;
use crate::Runtime::Error::{Enum, Result::Type};

/// Write the file back, and report whether the text changed.
pub fn Fn(File:&NPMFile::Struct) -> Type<bool> {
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
