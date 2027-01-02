//! # Build::Pipeline::Stage::Command: The exact standalone command (or
//! in-process owner call) for this stage.

impl super::Enum {
	/// The exact standalone command (or in-process owner call) for this stage.
	pub const fn Command(&self) -> &'static str { self.Descriptor().Command }
}
