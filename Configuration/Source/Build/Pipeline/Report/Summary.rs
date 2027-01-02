//! # Build::Pipeline::Report::Summary: One-line outcome summary shared by both
//! CLI adapters.

impl super::Struct {
	/// One-line outcome summary shared by both CLI adapters.
	pub fn Summary(&self) -> String {
		format!(
			"stages={} ran={} resumed={} failed={}",
			self.Stages.len(),
			self.Ran().len(),
			self.Resumed().len(),
			self.Failed().len()
		)
	}
}
