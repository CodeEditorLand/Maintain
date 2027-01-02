//! # Build::Pipeline::Stage::Owner: The source owner that implements the stage.

impl super::Enum {
	/// The source owner that implements the stage.
	pub const fn Owner(&self) -> &'static str { self.Descriptor().Owner }
}
