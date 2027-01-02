//! # StateAuthority::Model::Report::DomainRow::As_Container: wrap one DomainRow row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> DomainRowContainer {
		DomainRowContainer::From_Body(
			format!("DomainRow:{}", self.Domain),
			self.clone(),
		)
	}
}

use super::Type::Type as DomainRowContainer;
