
//! # Codegen::Product::Read: read `product.json`, or refuse it
//!
//! ## What this is
//!
//! The one reader of `Element/Sky/Public/product.json`: the path, the text
//! and the parsed value, or the refusal that names the file.
//!
//! ## Why it exists
//!
//! Two passes need the document and neither may re-derive its location or
//! its parse: the identity generator renders constants from it, and the
//! merge compares against the text it read. One reader means both see the
//! same file and the same strict-JSON rule.
//!
//! ## What it refuses
//!
//! - A lenient parse: the value is strict JSON, so a file with comments is
//!   refused instead of being rewritten into a form its author never wrote.
//! - A silent default: a missing or unreadable file is an error that names
//!   the path, never an empty document.

use std::{
	fs,
	path::Path,
};

use crate::Runtime::Error::{Enum, Result::Type};

use super::Struct;

/// Read `product.json`, or refuse when it is not strict JSON.
pub fn Fn(LandRoot:&Path) -> Type<Struct> {
	let At = LandRoot.join("Element/Sky/Public/product.json");

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let Data = serde_json::from_str(&Text).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Ok(Struct {
		Path: At,
		Text,
		Data,
	})
}
