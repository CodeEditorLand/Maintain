//! # Release::Bump::Config::Version: The key a package declares its own version under.

/// The key a package declares its own version under.
pub(crate) const Const:&str = "version";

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
