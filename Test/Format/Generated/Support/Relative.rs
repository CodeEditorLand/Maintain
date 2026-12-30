//! # Test::Format::Generated::Support::Relative: One target's path, as the fixture names it.

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Format::{
	Context::{Generated, Tree},
	Kind,
};

/// One target's path, as the fixture names it.
pub(crate) fn Fn(Root:&Path, At:&Path) -> String {
	Hosted::Path::Relative::Fn(Root, At)
		.expect("every target is inside the fixture")
}
