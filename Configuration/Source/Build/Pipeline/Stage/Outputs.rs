//! # Build::Pipeline::Stage::Outputs: Declared root-relative output selectors
//! for affected-stage selection.

impl super::Enum {
	/// Declared root-relative output selectors for affected-stage selection.
	pub fn Outputs(&self) -> &'static [&'static str] {
		self.Descriptor().Outputs
	}
}
