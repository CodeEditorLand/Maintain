//! # Build::Pipeline::Report::With_Impact: Attach the Impact closure context
//! supplied by the caller that selected this run; returns the updated report
//! for chaining.

impl super::Struct {
	/// Attach the Impact closure context supplied by the caller that selected
	/// this run; returns the updated report for chaining.
	pub fn With_Impact(
		mut self,

		Impact: crate::Validate::Impact::Closure,
	) -> Self {
		self.Impact = Some(Impact);

		self
	}
}
