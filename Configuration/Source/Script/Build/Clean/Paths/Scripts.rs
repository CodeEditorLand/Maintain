//! # Script::Build::Clean::Paths::Scripts: The JavaScript codegen trees the clean step removes.
//!
//! Empty: Wind's `Configuration` tree is authored source (Defines, Route,
//! RouteCatalog) and no maintained in-tree JavaScript codegen tree remains.

/// The JavaScript codegen trees the clean step removes.
pub(crate) const Const:[&str; 0] = [];

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Walk::Entry::Struct as Entry;
