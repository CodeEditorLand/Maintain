//! # Build::Pipeline::Status::Label: Stable outcome spelling.

impl super::Enum {
	/// Stable outcome spelling.
	pub const fn Label(&self) -> &'static str {
		match self {
			Self::Ran => "ran",

			Self::Resumed => "resumed",

			Self::Failed => "failed",
		}
	}
}
