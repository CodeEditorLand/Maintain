//! # Release::Bump::Source::Read: Read one manifest as text.

/// Read one manifest as text.
pub fn Fn(At:&Path) -> ErrorResultType<String> {
	fs::read_to_string(At)
		.map_err(|Cause| RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause)))
}

use std::{
	fs,
	path::Path,
};

use toml_edit::{
	Value,
	value,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
