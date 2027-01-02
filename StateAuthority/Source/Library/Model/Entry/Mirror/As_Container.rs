//! # StateAuthority::Model::Entry::Mirror::As_Container: wrap one Mirror row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> MirrorContainer {
		MirrorContainer::From_Body(
			format!("Mirror:{}", self.Path),
			self.clone(),
		)
	}
}

use super::Type::Type as MirrorContainer;
