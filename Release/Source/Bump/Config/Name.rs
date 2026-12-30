//! # Release::Bump::Config::Name: The key a package declares its own name under.

/// The key a package declares its own name under.
pub const Const:&str = "name";

use std::{
	fs,
	path::{Path, PathBuf},
};

use toml_edit::{DocumentMut, Item, Table, Value, value};
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Pool;

use crate::Member::Struct;
