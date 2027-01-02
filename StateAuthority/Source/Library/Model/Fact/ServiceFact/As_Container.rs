//! # StateAuthority::Model::Fact::ServiceFact::As_Container: wrap one ServiceFact row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceFactContainer {
		ServiceFactContainer::From_Body(
			format!("ServiceFact:{}", self.BagKey),
			self.clone(),
		)
	}
}

use super::Type::Type as ServiceFactContainer;
