//! # Build::Pipeline::Stage::Owner_Inputs: Source paths whose content forms the
//! stage owner's semantic identity.

impl super::Enum {
	/// Source paths whose content forms the stage owner's semantic identity.
	pub fn Owner_Inputs(&self) -> &'static [&'static str] {
		self.Descriptor().Owner_Inputs
	}
}
