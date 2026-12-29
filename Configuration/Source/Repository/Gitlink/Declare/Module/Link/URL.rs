//! # Repository::Gitlink::Declare::Module::Link::URL: The URL a missing section should carry.

/// The URL a missing section should carry.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	At:&Path,

	Path:&str,
) -> Option<String> {
	match Handle.config() {
		Ok(Settings) => {
			match Settings.get_string(&format!("submodule.{}.url", Path)) {
				Ok(Found) => return Some(Found),

				Err(_) => {},
			}
		},

		Err(_) => {},
	}

	let Child = git2::Repository::open(At.join(Path)).ok()?;

	crate::Repository::RemoteAccess::Access::Remote::URL::Fn(&Child, "Source")
}

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Pool,
	Report,
};
