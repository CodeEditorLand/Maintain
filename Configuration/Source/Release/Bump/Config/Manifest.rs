//! # Release::Bump::Config::Manifest: The manifest file name (`Cargo.toml`).

/// The manifest file name (`Cargo.toml`).
pub(crate) const Const:&str = "Cargo.toml";

use std::{
	fs,
	path::{Path, PathBuf},
};

use toml_edit::{DocumentMut, Item, Table, Value, value};

use crate::{
	Release::Member::Struct,
	Runtime::{
		Error::{Enum, Result::Type},
		Pool,
	},
};
