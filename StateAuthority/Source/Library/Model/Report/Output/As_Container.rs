//! # StateAuthority::Model::Report::Output::As_Container: wrap one Output row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this derivation output as one canonical Container row.
	pub fn As_Container(&self) -> OutputContainer {
		OutputContainer::From_Body(
			String::from("StateAuthority:Output"),
			self.clone(),
		)
	}
}

use super::Type::Type as OutputContainer;
