//! # Release::Bump::Source::Members: The member directories the root declares, in the order it declares them.

/// The member directories the root declares, in the order it declares them.
pub(crate) fn Fn(Document:&DocumentMut) -> Vec<String> {
	let Workspace = match Document.as_table().get("workspace") {
		Some(Item::Table(Each)) => Each,

		_ => return Vec::new(),
	};

	let Listed = match Workspace.get("members") {
		Some(Item::Value(Value::Array(Each))) => Each,

		_ => return Vec::new(),
	};

	let mut Found:Vec<String> = Vec::new();

	for Each in Listed.iter() {
		match Each.as_str() {
			Some(Matched) => Found.push(Matched.to_string()),

			None => {},
		}
	}

	Found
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
