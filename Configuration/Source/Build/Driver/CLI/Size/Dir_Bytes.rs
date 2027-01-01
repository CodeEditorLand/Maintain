//! # Build::Driver::CLI::Size::Dir_Bytes: Total bytes of a file or a tree.

/// Total bytes of a file or a tree through the shared `Hosted::Scan::Size`
/// owner (no local `read_dir` recursion).
pub(crate) fn Fn(At:&std::path::Path) -> std::io::Result<u64> {

	Hosted::Scan::Size::Bytes(At)
}

use crate::{
	Build::Driver::CLI::{
		Resolve::{
			Build::Fn as Build,
		},
		Size::Size::Fn as Size,
	},
};

use self::Fn as Dir_Bytes;
