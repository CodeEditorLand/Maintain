//! # Build::Pipeline::Stage::Green: What a green result proves.

impl super::Enum {
	/// What a green result proves.
	pub const fn Green(&self) -> &'static str { self.Descriptor().Green }
}
