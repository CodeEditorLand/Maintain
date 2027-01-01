//! # Test::Export::Support::Environment::ImplDrop: Restores one process environment variable when dropped.

impl Drop for super::SupportEnvironment {

	fn drop(&mut self) {
		match &self.Previous {
			Some(Value) => unsafe {
				std::env::set_var(&self.Key, Value);
			},

			None => unsafe {
				std::env::remove_var(&self.Key);
			},
		}
	}
}
