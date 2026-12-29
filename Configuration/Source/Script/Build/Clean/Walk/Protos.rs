//! # Script::Build::Clean::Walk::Protos: Every `.proto` file the shell bumped, outside a vendor or build tree.

/// Every `.proto` file the shell bumped, outside a vendor or build tree.
pub(crate) fn Fn(LandRoot:&Path) -> Vec<PathBuf> {
	crate::Runtime::Walk::Fn::Fn(
		&LandRoot.join("Element"),
		|Entry:&Entry| {
			crate::Script::Build::Clean::Walk::Keep::Fn(&Entry.Path, LandRoot)
		},
		|Entry:&Entry| {
			Entry.File
				&& (Entry.Path).extension().and_then(|Each| Each.to_str())
					== Some("proto")
		},
	)
	.Paths
}

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;
