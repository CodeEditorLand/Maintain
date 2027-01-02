//! # Build::Pipeline::Stage::Red: What a red result names.

impl super::Enum {
	/// What a red result names.
	pub const fn Red(&self) -> &'static str { self.Descriptor().Red }
}
