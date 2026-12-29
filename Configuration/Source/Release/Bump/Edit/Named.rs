//! # Release::Bump::Edit::Named: The name a member declares, or none when it declares none.

/// The name a member declares, or none when it declares none.
pub(crate) fn Fn(Document:&DocumentMut) -> Option<String> {
	let Package = match Document.as_table().get("package") {
		Some(Item::Table(Each)) => Each,

		_ => return None,
	};

	match Package.get(crate::Release::Bump::Config::Name::Const) {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		_ => None,
	}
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
