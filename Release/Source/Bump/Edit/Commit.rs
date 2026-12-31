//! # Release::Bump::Edit::Commit: Write the document back, and report whether the text changed.

/// Write the document back, and report whether the text changed.
pub fn Fn(At:&Path, Before:&str, Document:&DocumentMut) -> ErrorResultType<bool> {
	let Next = Document.to_string();

	if Next == Before {
		return Ok(false);
	}

	Hosted::File::WriteChanged::Fn(At, &Next).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Ok(true)
}

use std::path::Path;

use toml_edit::{
	DocumentMut,
	Value,
	value,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
