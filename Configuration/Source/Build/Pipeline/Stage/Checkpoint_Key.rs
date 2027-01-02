//! # Build::Pipeline::Stage::Checkpoint_Key: Semantic checkpoint slot key in
//! the shared verification ledger.

impl super::Enum {
	/// Semantic checkpoint slot key in the shared verification ledger.
	pub fn Checkpoint_Key(&self) -> &'static str { self.ID() }
}
