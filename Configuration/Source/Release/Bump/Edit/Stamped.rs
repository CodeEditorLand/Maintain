//! # Release::Bump::Edit::Stamped: Replace the version a member declares, or none when it declares none.

/// Replace the version a member declares, or none when it declares none.
pub(crate) fn Fn(Document:&mut DocumentMut, Target:&str) -> Option<String> {
	let Package = match Document.as_table_mut().get_mut("package") {
		Some(Item::Table(Each)) => Each,

		_ => return None,
	};

	let Current =
		match Package.get(crate::Release::Bump::Config::Version::Const) {
			Some(Item::Value(Value::String(Each))) => Each.value().to_string(),

			_ => return None,
		};

	Package.insert(crate::Release::Bump::Config::Version::Const, value(Target));

	Some(Current)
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
