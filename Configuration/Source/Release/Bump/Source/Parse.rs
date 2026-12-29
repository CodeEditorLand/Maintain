//! # Release::Bump::Source::Parse: Parse one manifest as a document that keeps its comments and order.

/// Parse one manifest as a document that keeps its comments and order.
pub(crate) fn Fn(Text:&str, At:&Path) -> Type<DocumentMut> {
	Text.parse::<DocumentMut>()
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
