//! # Release::Bump::Edit::Rooted: Stamp the workspace version, creating the table when the root has none.

/// Stamp the workspace version, creating the table when the root has none.
pub(crate) fn Fn(Document:&mut DocumentMut, Target:&str) -> Type<()> {
	let Root = Document.as_table_mut();

	if !Root.contains_key("workspace") {
		Root.insert("workspace", Item::Table(Table::new()));
	}

	let Workspace = match Root.get_mut("workspace") {
		Some(Item::Table(Each)) => Each,

		_ => {
			return Err(Enum::Manifest(
				"[workspace] is not a table".to_string(),
			));
		},
	};

	if !Workspace.contains_key("package") {
		Workspace.insert("package", Item::Table(Table::new()));
	}

	(match Workspace.get_mut("package") {
		Some(Item::Table(Each)) => Each,

		_ => {
			return Err(Enum::Manifest(
				"[workspace.package] is not a table".to_string(),
			));
		},
	})
	.insert(crate::Release::Bump::Config::Version::Const, value(Target));

	Ok(())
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
