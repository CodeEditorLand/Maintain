//! # Build::Coordinator::Vocabulary::Stage_Kind::Is_Read_Only: whether a stage of this kind is read-only so Run_Mode::Check may admit it

impl super::Enum {
	/// Whether a stage of this kind is read-only, so `Run_Mode::Check` may
	/// admit it. Unknown `Named` stages are treated as writing.
	pub fn Is_Read_Only(&self) -> bool {
		matches!(
			self,
			Stage_Kind::Resolve
				| Stage_Kind::Facts
				| Stage_Kind::Derive
				| Stage_Kind::Verify
				| Stage_Kind::Size
		)
	}
}

use super::Enum as Stage_Kind;
