//! # StateAuthority::Model::Fact::GateFact::As_Container: wrap one GateFact row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> GateFactContainer {
		GateFactContainer::From_Body(
			format!("GateFact:{}", self.Symbol),
			self.clone(),
		)
	}
}

use super::Type::Type as GateFactContainer;
