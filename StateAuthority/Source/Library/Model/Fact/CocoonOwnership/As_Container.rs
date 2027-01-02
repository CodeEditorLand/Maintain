//! # StateAuthority::Model::Fact::CocoonOwnership::As_Container: wrap one CocoonOwnership row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> CocoonOwnershipContainer {
		CocoonOwnershipContainer::From_Body(
			format!("CocoonOwnership:{}", self.Source),
			self.clone(),
		)
	}
}

use super::Type::Type as CocoonOwnershipContainer;
