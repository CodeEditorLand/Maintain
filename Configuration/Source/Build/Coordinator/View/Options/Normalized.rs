//! # Build::Coordinator::View::Options::Normalized: clamp every bound into its documented range

impl super::Struct {
	/// Clamp every bound into its documented range.
	pub(in crate::Build::Coordinator) fn Normalized(mut self) -> Self {
		self.Capacity = self.Capacity.clamp(1, 4096);

		self.Completion_Capacity = self.Completion_Capacity.clamp(1, 4096);

		self.Max_In_Flight = self.Max_In_Flight.clamp(1, 64);

		self.Ledger = self.Ledger.min(1024);

		self
	}
}
