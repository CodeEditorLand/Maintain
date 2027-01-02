//! # Build::Pipeline::Report::With_Verification_Prune: Attach a verification
//! prune summary supplied by maintenance; returns the updated report for
//! chaining.

impl super::Struct {
	/// Attach a verification prune summary supplied by maintenance; returns the
	/// updated report for chaining.
	pub fn With_Verification_Prune(
		mut self,

		Prune: crate::Validate::Incremental::Prune_Report,
	) -> Self {
		self.Verification_Prune = Some(Prune);

		self
	}
}
