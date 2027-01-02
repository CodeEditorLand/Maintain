//! # Build::Coordinator::Test::Gate::Release: release every waiter blocked on the gate

impl super::Struct {
	/// Release the gate and wake every waiter.
	pub(in crate::Build::Coordinator::Test) fn Release(&self) {
		let mut Open =
			self.Open.lock().unwrap_or_else(|Each| Each.into_inner());

		*Open = true;

		self.Signal.notify_all();
	}
}
