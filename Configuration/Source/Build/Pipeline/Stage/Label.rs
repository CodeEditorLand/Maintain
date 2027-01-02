//! # Build::Pipeline::Stage::Label: The human-readable stage label.

impl super::Enum {
	/// The human-readable stage label.
	pub const fn Label(&self) -> &'static str { self.Descriptor().Label }
}
