//! # StateAuthority::Model::Entry::RemovedSymbol::As_Container: wrap one RemovedSymbol row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> RemovedSymbolContainer {
		RemovedSymbolContainer::From_Body(
			format!("RemovedSymbol:{}", self.Symbol),
			self.clone(),
		)
	}
}

use super::Type::Type as RemovedSymbolContainer;
