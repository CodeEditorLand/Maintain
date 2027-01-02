//! # StateAuthority::Model::Report::DerivedFrom::As_Container: wrap one DerivedFrom row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> DerivedFromContainer {
		DerivedFromContainer::From_Body(
			format!("DerivedFrom:{}", self.UpstreamServices),
			self.clone(),
		)
	}
}

use super::Type::Type as DerivedFromContainer;
