//! # Release::Bump::Config::Name: The key a package declares its own name under.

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

/// The key a package declares its own name under.
pub(crate) const Const:&str = "name";
