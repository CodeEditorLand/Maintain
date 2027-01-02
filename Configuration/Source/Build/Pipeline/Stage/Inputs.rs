//! # Build::Pipeline::Stage::Inputs: Declared root-relative input selectors for
//! affected-stage selection.

impl super::Enum {
	/// Declared root-relative input selectors for affected-stage selection.
	pub fn Inputs(&self) -> &'static [&'static str] { self.Descriptor().Inputs }
}
