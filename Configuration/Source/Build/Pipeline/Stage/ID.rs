//! # Build::Pipeline::Stage::ID: Stable kebab semantic identifier, also the
//! checkpoint slot key.

impl super::Enum {
	/// Stable kebab semantic identifier, also the checkpoint slot key.
	pub fn ID(&self) -> &'static str { self.Descriptor().ID }
}
