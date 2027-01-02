//! # StateAuthority::Model::Input::New: build an input for the Land root

impl super::Struct::Struct {
	pub fn New(Root: impl Into<std::path::PathBuf>) -> Self {
		Input { Root: Root.into() }
	}
}

use super::Struct::Struct as Input;
