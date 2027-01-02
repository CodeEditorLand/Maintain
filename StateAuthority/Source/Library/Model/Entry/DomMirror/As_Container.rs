//! # StateAuthority::Model::Entry::DomMirror::As_Container: wrap one DomMirror row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> DomMirrorContainer {
		DomMirrorContainer::From_Body(
			format!("DomMirror:{}", self.Channel),
			self.clone(),
		)
	}
}

use super::Type::Type as DomMirrorContainer;
