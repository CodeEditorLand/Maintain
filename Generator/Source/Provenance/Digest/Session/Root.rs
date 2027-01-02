//! # Provenance::Digest::Session::Root: the root this session reads

impl<'a> super::Struct<'a> {
	/// The root this session reads.
	pub fn Root(&self) -> &Path { self.Inner.Root() }
}

use std::path::Path;
