//! # Script::Build::Clean::Walk::Protos: Every `.proto` file the shell bumped, outside a vendor, build or workspace-excluded tree.

/// Every `.proto` file the shell bumped, outside a vendor, build or
/// workspace-excluded tree.
pub(crate) fn Fn(LandRoot:&Path) -> Vec<PathBuf> {
	let Excluded =
		crate::Build::Resolution::WorkspaceTopology::Member::Exclude_List(LandRoot);

	::Runtime::Walk::Fn::Fn(
		&LandRoot.join("Element"),
		|Entry:&Entry| {
			crate::Script::Build::Clean::Walk::Keep::Fn(&Entry.Path, LandRoot)
				&& !crate::Build::Resolution::WorkspaceTopology::Member::Excludes_Path(
					LandRoot,
					&Excluded,
					&Entry.Path,
				)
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
use ::Runtime::Walk::Entry::Struct as Entry;
