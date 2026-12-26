//! # Script::Release::Notarize::Setup::Resolve: Resolve a configured path against the Mountain directory when relative.

/// Resolve a configured path against the Mountain directory when relative.
pub(crate) fn Fn(Mountain:&Path, Configured:&str) -> PathBuf {

	let Path = Path::new(Configured);

	match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => Mountain.join(Path),
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command::{self, Output::Struct as Output},
	Error::{Enum, Result::Type},
};
