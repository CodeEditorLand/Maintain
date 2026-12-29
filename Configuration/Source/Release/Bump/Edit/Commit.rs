//! # Release::Bump::Edit::Commit: Write the document back, and report whether the text changed.

/// Write the document back, and report whether the text changed.
pub(crate) fn Fn(At:&Path, Before:&str, Document:&DocumentMut) -> Type<bool> {
	let Next = Document.to_string();

	if Next == Before {
		return Ok(false);
	}

	Hosted::File::WriteChanged::Fn(At, &Next).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Ok(true)
}

use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Table, Value, value};

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Release::Member::Struct,
};
use ::Runtime::Pool;
