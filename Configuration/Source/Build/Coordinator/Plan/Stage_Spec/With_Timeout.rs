//! # Build::Coordinator::Plan::Stage_Spec::With_Timeout: set this stage own deadline

impl super::Struct {
	/// Set this stage's own deadline.
	pub fn With_Timeout(mut self, Timeout: Duration) -> Self {
		self.Timeout = Some(Timeout);

		self
	}
}

use std::time::Duration;
