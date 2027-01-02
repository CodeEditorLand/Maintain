//! # StateAuthority::Model::Fact::Projection::As_Container: wrap one Projection row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectionContainer {
		ProjectionContainer::From_Body(
			format!("Projection:{}", self.Component),
			self.clone(),
		)
	}
}

use super::Type::Type as ProjectionContainer;
