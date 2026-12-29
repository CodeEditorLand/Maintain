//! # Release::Bump::Source::Read: Read one manifest as text.

/// Read one manifest as text.
pub(crate) fn Fn(At:&Path) -> Type<String> {
	fs::read_to_string(At)
		.map_err(|Cause| Enum::Manifest(format!("{}: {}", At.display(), Cause)))
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use toml_edit::{DocumentMut, Item, Table, Value, value};

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Release::Member::Struct,
};
use ::Runtime::Pool;
