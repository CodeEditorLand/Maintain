//! # Release::Bump::Config::Name: The key a package declares its own name under.

/// The key a package declares its own name under.
pub(crate) const Const:&str = "name";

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
