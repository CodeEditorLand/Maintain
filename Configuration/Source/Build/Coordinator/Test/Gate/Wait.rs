//! # Build::Coordinator::Test::Gate::Wait: block until the gate is released

impl super::Struct {
	/// Block until the gate is released.
	pub(in crate::Build::Coordinator::Test) fn Wait(&self) {
		let mut Open =
			self.Open.lock().unwrap_or_else(|Each| Each.into_inner());

		while !*Open {
			Open = self
				.Signal
				.wait(Open)
				.unwrap_or_else(|Each| Each.into_inner());
		}
	}
}
